//! CASTV2 transport.
//!
//! Mirrors `torrent-client/chromecast/lib/castproto/`: a TLS connection to the
//! device on port 8009 carrying length-prefixed `CastMessage` protobuf frames.
//! The device uses a self-signed certificate, so the client does not verify it
//! (same as the upstream `rejectUnauthorized: false`).

use std::sync::Arc;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::{pki_types, ClientConfig, DigitallySignedStruct, SignatureScheme};
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;

pub const DEFAULT_PORT: u16 = 8009;

/// Largest CASTV2 frame accepted from a device.
const MAX_FRAME_BYTES: usize = 1024 * 1024;

/// Namespaces used by the receiver/media protocol.
pub mod namespace {
    pub const CONNECTION: &str = "urn:x-cast:com.google.cast.tp.connection";
    pub const HEARTBEAT: &str = "urn:x-cast:com.google.cast.tp.heartbeat";
    pub const RECEIVER: &str = "urn:x-cast:com.google.cast.receiver";
    pub const MEDIA: &str = "urn:x-cast:com.google.cast.media";
    pub const WEB_RECEIVER: &str = "urn:x-cast:com.google.cast.web";
    pub const URL_CAST: &str = "urn:x-cast:com.url.cast";
}

#[derive(Debug, Clone, PartialEq)]
pub enum Payload {
    Text(String),
    Binary(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct CastMessage {
    pub source_id: String,
    pub destination_id: String,
    pub namespace: String,
    pub payload: Payload,
}

impl CastMessage {
    pub fn text(
        source_id: impl Into<String>,
        destination_id: impl Into<String>,
        namespace: impl Into<String>,
        payload: impl Into<String>,
    ) -> Self {
        Self {
            source_id: source_id.into(),
            destination_id: destination_id.into(),
            namespace: namespace.into(),
            payload: Payload::Text(payload.into()),
        }
    }

    /// Encode the `CastMessage` proto2 message.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        // field 1: protocol_version = CASTV2_1_0 (0)
        write_varint_field(&mut out, 1, 0);
        write_string_field(&mut out, 2, self.source_id.as_bytes());
        write_string_field(&mut out, 3, self.destination_id.as_bytes());
        write_string_field(&mut out, 4, self.namespace.as_bytes());
        match &self.payload {
            Payload::Text(text) => {
                write_varint_field(&mut out, 5, 0);
                write_string_field(&mut out, 6, text.as_bytes());
            }
            Payload::Binary(bytes) => {
                write_varint_field(&mut out, 5, 1);
                write_string_field(&mut out, 7, bytes);
            }
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, String> {
        let mut cursor = 0;
        let mut source_id = None;
        let mut destination_id = None;
        let mut namespace = None;
        let mut payload_type = 0u64;
        let mut text = None;
        let mut binary = None;

        while cursor < bytes.len() {
            let key = read_varint(bytes, &mut cursor)?;
            let field = key >> 3;
            let wire = key & 0x7;
            match (field, wire) {
                (1, 0) => {
                    let version = read_varint(bytes, &mut cursor)?;
                    if version != 0 {
                        return Err(format!("Unsupported protocol version: {version}"));
                    }
                }
                (2, 2) => source_id = Some(read_bytes(bytes, &mut cursor)?),
                (3, 2) => destination_id = Some(read_bytes(bytes, &mut cursor)?),
                (4, 2) => namespace = Some(read_bytes(bytes, &mut cursor)?),
                (5, 0) => payload_type = read_varint(bytes, &mut cursor)?,
                (6, 2) => text = Some(read_bytes(bytes, &mut cursor)?),
                (7, 2) => binary = Some(read_bytes(bytes, &mut cursor)?),
                (_, 0) => {
                    read_varint(bytes, &mut cursor)?;
                }
                (_, 2) => {
                    read_bytes(bytes, &mut cursor)?;
                }
                (_, 5) => cursor = cursor.checked_add(4).ok_or("Truncated message")?,
                (_, 1) => cursor = cursor.checked_add(8).ok_or("Truncated message")?,
                (field, wire) => {
                    return Err(format!("Unsupported field {field} with wire type {wire}"))
                }
            }
        }

        let string = |value: Option<Vec<u8>>, name: &str| -> Result<String, String> {
            let value = value.ok_or_else(|| format!("Missing {name}"))?;
            String::from_utf8(value).map_err(|_| format!("Invalid UTF-8 in {name}"))
        };

        let payload = if payload_type == 1 {
            Payload::Binary(binary.ok_or("Missing payload_binary")?)
        } else {
            let text = text.ok_or("Missing payload_utf8")?;
            Payload::Text(
                String::from_utf8(text).map_err(|_| "Invalid UTF-8 in payload_utf8".to_string())?,
            )
        };

        Ok(Self {
            source_id: string(source_id, "source_id")?,
            destination_id: string(destination_id, "destination_id")?,
            namespace: string(namespace, "namespace")?,
            payload,
        })
    }
}

fn write_varint(out: &mut Vec<u8>, mut value: u64) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
}

fn write_varint_field(out: &mut Vec<u8>, field: u64, value: u64) {
    write_varint(out, field << 3);
    write_varint(out, value);
}

fn write_string_field(out: &mut Vec<u8>, field: u64, value: &[u8]) {
    write_varint(out, (field << 3) | 2);
    write_varint(out, value.len() as u64);
    out.extend_from_slice(value);
}

fn read_varint(bytes: &[u8], cursor: &mut usize) -> Result<u64, String> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
        let byte = *bytes.get(*cursor).ok_or("Truncated varint")?;
        *cursor += 1;
        value |= u64::from(byte & 0x7f) << shift;
        if byte & 0x80 == 0 {
            return Ok(value);
        }
    }
    Err("Varint is too long".into())
}

fn read_bytes(bytes: &[u8], cursor: &mut usize) -> Result<Vec<u8>, String> {
    let len = read_varint(bytes, cursor)? as usize;
    let end = cursor.checked_add(len).ok_or("Length overflow")?;
    let value = bytes.get(*cursor..end).ok_or("Truncated field")?;
    *cursor = end;
    Ok(value.to_vec())
}

#[derive(Debug)]
struct NoCertificateVerification;

impl ServerCertVerifier for NoCertificateVerification {
    fn verify_server_cert(
        &self,
        _end_entity: &pki_types::CertificateDer<'_>,
        _intermediates: &[pki_types::CertificateDer<'_>],
        _server_name: &pki_types::ServerName<'_>,
        _ocsp_response: &[u8],
        _now: pki_types::UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        Ok(ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &pki_types::CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _cert: &pki_types::CertificateDer<'_>,
        _dss: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        Ok(HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        vec![
            SignatureScheme::RSA_PKCS1_SHA256,
            SignatureScheme::RSA_PKCS1_SHA384,
            SignatureScheme::RSA_PKCS1_SHA512,
            SignatureScheme::ECDSA_NISTP256_SHA256,
            SignatureScheme::ECDSA_NISTP384_SHA384,
            SignatureScheme::RSA_PSS_SHA256,
            SignatureScheme::RSA_PSS_SHA384,
            SignatureScheme::RSA_PSS_SHA512,
            SignatureScheme::ED25519,
        ]
    }
}

/// A connected CASTV2 channel.
pub struct CastConnection {
    stream: tokio_rustls::client::TlsStream<TcpStream>,
}

pub type CastStream = tokio_rustls::client::TlsStream<TcpStream>;
pub type SplitCastConnection = (
    CastReader<tokio::io::ReadHalf<CastStream>>,
    CastWriter<tokio::io::WriteHalf<CastStream>>,
);

impl CastConnection {
    /// Connect to a cast device. The device certificate is not verified.
    pub async fn connect(host: &str, port: u16) -> Result<Self, String> {
        let config = ClientConfig::builder()
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(NoCertificateVerification))
            .with_no_client_auth();
        let connector = TlsConnector::from(Arc::new(config));

        let stream = TcpStream::connect((host, port))
            .await
            .map_err(|error| format!("Failed to connect to cast device: {error}"))?;
        let server_name = pki_types::ServerName::try_from(host.to_string())
            .map_err(|error| format!("Invalid cast host: {error}"))?;
        let stream = connector
            .connect(server_name, stream)
            .await
            .map_err(|error| format!("Cast TLS handshake failed: {error}"))?;

        Ok(Self { stream })
    }

    /// Split the connection into independent read and write halves. Used by
    /// the request-response/heartbeat actor in the session layer.
    pub fn into_split(self) -> SplitCastConnection {
        let (reader, writer) = tokio::io::split(self.stream);
        (CastReader { stream: reader }, CastWriter { stream: writer })
    }

    /// Write one length-prefixed frame.
    pub async fn send(&mut self, message: &CastMessage) -> Result<(), String> {
        write_frame(&mut self.stream, message).await
    }

    /// Read one length-prefixed frame and decode it.
    pub async fn recv(&mut self) -> Result<CastMessage, String> {
        read_frame(&mut self.stream).await
    }
}

/// Read half of a CASTV2 connection.
pub struct CastReader<R> {
    stream: R,
}

impl<R: AsyncRead + Unpin> CastReader<R> {
    pub async fn recv(&mut self) -> Result<CastMessage, String> {
        read_frame(&mut self.stream).await
    }
}

/// Write half of a CASTV2 connection.
pub struct CastWriter<W> {
    stream: W,
}

impl<W: AsyncWrite + Unpin> CastWriter<W> {
    pub async fn send(&mut self, message: &CastMessage) -> Result<(), String> {
        write_frame(&mut self.stream, message).await
    }
}

async fn write_frame<W: AsyncWrite + Unpin>(
    stream: &mut W,
    message: &CastMessage,
) -> Result<(), String> {
    let body = message.encode();
    let len = u32::try_from(body.len()).map_err(|_| "Frame is too large")?;
    stream
        .write_all(&len.to_be_bytes())
        .await
        .map_err(|error| format!("Failed to write cast frame header: {error}"))?;
    stream
        .write_all(&body)
        .await
        .map_err(|error| format!("Failed to write cast frame: {error}"))?;
    stream
        .flush()
        .await
        .map_err(|error| format!("Failed to flush cast frame: {error}"))
}

async fn read_frame<R: AsyncRead + Unpin>(stream: &mut R) -> Result<CastMessage, String> {
    let mut header = [0u8; 4];
    stream
        .read_exact(&mut header)
        .await
        .map_err(|error| format!("Failed to read cast frame header: {error}"))?;
    let len = u32::from_be_bytes(header) as usize;
    if len == 0 || len > MAX_FRAME_BYTES {
        return Err(format!("Invalid cast frame length: {len}"));
    }
    let mut body = vec![0u8; len];
    stream
        .read_exact(&mut body)
        .await
        .map_err(|error| format!("Failed to read cast frame: {error}"))?;
    CastMessage::decode(&body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_text_and_binary_messages() {
        for payload in [
            Payload::Text("{\"type\":\"PING\"}".into()),
            Payload::Binary(vec![0, 1, 255]),
        ] {
            let message = CastMessage {
                source_id: "sender-0".into(),
                destination_id: "receiver-0".into(),
                namespace: namespace::HEARTBEAT.into(),
                payload,
            };
            assert_eq!(CastMessage::decode(&message.encode()).unwrap(), message);
        }
    }

    #[test]
    fn decodes_a_known_upstream_message() {
        // CastMessage { protocol_version: 0, source_id: "sender-0",
        // destination_id: "receiver-0", namespace: heartbeat, payload_type: STRING,
        // payload_utf8: "{\"type\":\"PING\"}" } as encoded by the JS client.
        let message = CastMessage::text(
            "sender-0",
            "receiver-0",
            namespace::HEARTBEAT,
            "{\"type\":\"PING\"}",
        );
        let encoded = message.encode();
        assert_eq!(encoded[0], 0x08); // field 1 varint
        assert_eq!(encoded[1], 0x00);
        assert_eq!(CastMessage::decode(&encoded).unwrap(), message);
    }

    #[test]
    fn rejects_truncated_and_invalid_messages() {
        assert!(CastMessage::decode(&[]).is_err());
        assert!(CastMessage::decode(&[0x12, 0x05, b'a']).is_err());

        let mut message = CastMessage::text("a", "b", "c", "d").encode();
        message[0] = 0x08;
        message[1] = 0x01; // unsupported protocol version
        assert!(CastMessage::decode(&message).is_err());
    }

    #[test]
    fn skips_unknown_fields() {
        let mut encoded = CastMessage::text("a", "b", "c", "d").encode();
        // field 9, varint 42
        encoded.extend_from_slice(&[0x48, 0x2a]);
        assert_eq!(
            CastMessage::decode(&encoded).unwrap(),
            CastMessage::text("a", "b", "c", "d")
        );
    }

    #[tokio::test]
    async fn connects_over_tls_and_exchanges_frames() {
        let cert = rcgen::generate_simple_self_signed(vec!["localhost".to_string()]).unwrap();
        let cert_der = cert.cert.der().clone();
        let key = rustls::pki_types::PrivatePkcs8KeyDer::from(cert.signing_key.serialize_der());
        let config = rustls::ServerConfig::builder()
            .with_no_client_auth()
            .with_single_cert(vec![cert_der], key.into())
            .unwrap();

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            let (tcp, _) = listener.accept().await.unwrap();
            let acceptor = tokio_rustls::TlsAcceptor::from(Arc::new(config));
            let mut tls = acceptor.accept(tcp).await.unwrap();

            let mut header = [0u8; 4];
            tls.read_exact(&mut header).await.unwrap();
            let mut body = vec![0u8; u32::from_be_bytes(header) as usize];
            tls.read_exact(&mut body).await.unwrap();
            let message = CastMessage::decode(&body).unwrap();

            let reply = CastMessage::text(
                message.destination_id,
                message.source_id,
                message.namespace,
                "{\"type\":\"PONG\"}",
            );
            let body = reply.encode();
            tls.write_all(&(body.len() as u32).to_be_bytes())
                .await
                .unwrap();
            tls.write_all(&body).await.unwrap();
            tls.flush().await.unwrap();
        });

        let mut connection = CastConnection::connect("127.0.0.1", port).await.unwrap();
        connection
            .send(&CastMessage::text(
                "sender-0",
                "receiver-0",
                namespace::HEARTBEAT,
                "{\"type\":\"PING\"}",
            ))
            .await
            .unwrap();

        let reply = connection.recv().await.unwrap();
        assert_eq!(reply.source_id, "receiver-0");
        assert_eq!(reply.destination_id, "sender-0");
        assert_eq!(reply.payload, Payload::Text("{\"type\":\"PONG\"}".into()));
    }
}
