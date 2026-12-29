//! DLNA/UPnP MediaRenderer discovery and AVTransport playback.
//!
//! Mirrors `torrent-client/dlna/*`: SOAP `SetAVTransportURI`, `Play`, `Stop`,
//! and `GetTransportInfo` polling, plus the DIDL-Lite metadata document sent
//! with the AVTransport URI.

use std::collections::HashMap;
use std::time::Duration;

use serde_json::Value;
use url::Url;
use xmltree::{Element, XMLNode};

pub const MEDIA_RENDERER_DEVICE_TYPE: &str = "urn:schemas-upnp-org:device:MediaRenderer:1";
const AV_TRANSPORT_PREFIX: &str = "urn:schemas-upnp-org:service:AVTransport:";
const POLL_INTERVAL: Duration = Duration::from_secs(2);
const HTTP_TIMEOUT: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DlnaDevice {
    pub friendly_name: String,
    pub host: String,
    pub control_url: String,
    pub service_type: String,
    pub device_id: String,
}

fn child_element<'a>(parent: &'a Element, name: &str) -> Option<&'a Element> {
    parent
        .children
        .iter()
        .filter_map(XMLNode::as_element)
        .find(|element| element.name == name)
}

fn child_text(parent: &Element, name: &str) -> Option<String> {
    child_element(parent, name)
        .and_then(|element| element.get_text())
        .map(|text| text.trim().to_string())
}

fn normalize_udn(udn: &str) -> String {
    let lower = udn.trim().to_lowercase();
    lower
        .strip_prefix("uuid:")
        .unwrap_or(lower.as_str())
        .to_string()
}

fn normalize_control_url(control_url: &str) -> String {
    match Url::parse(control_url) {
        Ok(mut url) => {
            url.set_fragment(None);
            url.to_string().to_lowercase()
        }
        Err(_) => control_url.trim().to_lowercase(),
    }
}

fn find_av_transport(device: &Element) -> Option<(String, String)> {
    if let Some(service_list) = child_element(device, "serviceList") {
        for service in service_list
            .children
            .iter()
            .filter_map(XMLNode::as_element)
            .filter(|element| element.name == "service")
        {
            let service_type = child_text(service, "serviceType").unwrap_or_default();
            if !service_type.starts_with(AV_TRANSPORT_PREFIX) {
                continue;
            }
            let control_url = child_text(service, "controlURL").unwrap_or_default();
            if control_url.is_empty() {
                continue;
            }
            return Some((control_url, service_type));
        }
    }

    if let Some(device_list) = child_element(device, "deviceList") {
        for embedded in device_list
            .children
            .iter()
            .filter_map(XMLNode::as_element)
            .filter(|element| element.name == "device")
        {
            if let Some(service) = find_av_transport(embedded) {
                return Some(service);
            }
        }
    }

    None
}

/// Parse a UPnP device description into a MediaRenderer description.
pub fn parse_description(xml: &str, description_url: &str) -> Option<DlnaDevice> {
    let root = Element::parse(xml.as_bytes()).ok()?;
    let device = child_element(&root, "device")?;
    let (raw_control_url, service_type) = find_av_transport(device)?;

    let friendly_name = child_text(device, "friendlyName").unwrap_or_default();
    if friendly_name.is_empty() {
        return None;
    }
    let raw_udn = child_text(device, "UDN").unwrap_or_default();

    let location_url = Url::parse(description_url).ok()?;
    let url_base = child_text(&root, "URLBase").unwrap_or_default();
    let base_value = if url_base.is_empty() {
        description_url.to_string()
    } else {
        url_base
    };
    let base_url = location_url.join(&base_value).ok()?;
    let control_url = base_url.join(raw_control_url.trim()).ok()?;
    let host = base_url
        .host_str()
        .filter(|host| !host.is_empty())
        .or_else(|| location_url.host_str().filter(|host| !host.is_empty()))?
        .to_string();
    let control_url = control_url.to_string();
    let device_id = if raw_udn.is_empty() {
        normalize_control_url(&control_url)
    } else {
        normalize_udn(&raw_udn)
    };
    if device_id.is_empty() {
        return None;
    }

    Some(DlnaDevice {
        friendly_name,
        host,
        control_url,
        service_type,
        device_id,
    })
}

fn http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(HTTP_TIMEOUT)
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

/// Fetch and parse a DLNA device description.
pub async fn fetch_device(client: &reqwest::Client, description_url: &str) -> Option<DlnaDevice> {
    let response = client.get(description_url).send().await.ok()?;
    if !response.status().is_success() {
        return None;
    }
    let text = response.text().await.ok()?;
    parse_description(&text, description_url)
}

fn escape_xml(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

fn xml_entry(tag: &str, value: &str) -> String {
    format!("<{tag}>{}</{tag}>", escape_xml(value))
}

fn metadata_text(value: Option<&Value>) -> String {
    match value {
        Some(Value::String(text)) => text.trim().to_string(),
        Some(Value::Number(number)) => number.to_string(),
        _ => String::new(),
    }
}

/// Build the DIDL-Lite metadata document sent to a DLNA renderer.
pub fn build_didl_lite_metadata(media: &Value) -> String {
    let metadata = media.get("metadata");
    let field = |name: &str| metadata_text(metadata.and_then(|value| value.get(name)));
    let content_id = media
        .get("contentId")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let content_type = media
        .get("contentType")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .unwrap_or("video/*");

    let mut entries = vec![
        xml_entry("dc:title", &field("episodeTitle")),
        "<upnp:class>object.item.videoItem</upnp:class>".to_string(),
    ];

    for (field_name, tag) in [
        ("seriesTitle", "upnp:album"),
        ("subtitle", "upnp:longDescription"),
        ("episodeTitle", "dc:description"),
        ("episode", "upnp:genre"),
        ("episodeNumber", "upnp:episodeNumber"),
        ("posterUrl", "upnp:albumArtURI"),
    ] {
        let value = field(field_name);
        if value.is_empty() {
            continue;
        }
        entries.push(xml_entry(tag, &value));
    }

    if !content_id.is_empty() {
        entries.push(format!(
            "<res protocolInfo=\"http-get:*:{}:*\">{}</res>",
            escape_xml(content_type),
            escape_xml(content_id)
        ));
    }

    [
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>",
        "<DIDL-Lite xmlns=\"urn:schemas-upnp-org:metadata-1-0/DIDL-Lite/\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:upnp=\"urn:schemas-upnp-org:metadata-1-0/upnp/\">",
        &format!("<item id=\"0\" parentID=\"-1\" restricted=\"1\">{}</item>", entries.join("")),
        "</DIDL-Lite>",
    ]
    .join("")
}

/// Build a SOAP 1.1 envelope for a UPnP AVTransport action.
pub fn build_soap_envelope(service_type: &str, action: &str, args: &[(&str, String)]) -> String {
    let payload = args
        .iter()
        .map(|(key, value)| format!("<{key}>{}</{key}>", escape_xml(value)))
        .collect::<String>();
    format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\"><s:Body><u:{action} xmlns:u=\"{}\">{payload}</u:{action}></s:Body></s:Envelope>",
        escape_xml(service_type)
    )
}

fn find_body(root: &Element) -> Option<&Element> {
    if root.name == "Body" {
        return Some(root);
    }
    if let Some(body) = child_element(root, "Body") {
        return Some(body);
    }
    for child in root.children.iter().filter_map(XMLNode::as_element) {
        if let Some(body) = find_body(child) {
            return Some(body);
        }
    }
    None
}

fn extract_fault(fault: &Element) -> Option<String> {
    if let Some(message) = child_text(fault, "faultstring").filter(|text| !text.is_empty()) {
        return Some(message);
    }
    let detail = child_element(fault, "detail")?;
    let upnp_error = child_element(detail, "UPnPError")?;
    let code = child_text(upnp_error, "errorCode").filter(|text| !text.is_empty());
    let description = child_text(upnp_error, "errorDescription").filter(|text| !text.is_empty());
    if code.is_none() && description.is_none() {
        return None;
    }
    Some(
        [code, description]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(": "),
    )
}

/// Parse a SOAP response body into its action response fields.
pub fn parse_soap_response(
    xml: &str,
    action: &str,
    status_ok: bool,
    status_label: &str,
) -> Result<HashMap<String, String>, String> {
    let root = match Element::parse(xml.as_bytes()) {
        Ok(root) => root,
        Err(_) => {
            if !status_ok {
                return Err(format!("SOAP request failed ({status_label})"));
            }
            return Ok(HashMap::new());
        }
    };
    let Some(body) = find_body(&root) else {
        if !status_ok {
            return Err(format!("SOAP request failed ({status_label})"));
        }
        return Ok(HashMap::new());
    };

    if let Some(fault) = child_element(body, "Fault") {
        return Err(extract_fault(fault).unwrap_or_else(|| format!("SOAP action failed: {action}")));
    }

    let response_name = format!("{action}Response");
    let action_response = child_element(body, &response_name).or_else(|| {
        body.children
            .iter()
            .filter_map(XMLNode::as_element)
            .find(|element| element.name.ends_with("Response"))
    });

    if !status_ok && action_response.is_none() {
        return Err(format!("SOAP request failed ({status_label})"));
    }

    let Some(action_response) = action_response else {
        return Ok(HashMap::new());
    };
    let mut fields = HashMap::new();
    for child in action_response
        .children
        .iter()
        .filter_map(XMLNode::as_element)
    {
        let text = child
            .get_text()
            .map(|text| text.trim().to_string())
            .unwrap_or_default();
        fields.insert(child.name.clone(), text);
    }
    Ok(fields)
}

async fn soap_request(
    client: &reqwest::Client,
    endpoint: &str,
    service_type: &str,
    action: &str,
    args: &[(&str, String)],
) -> Result<HashMap<String, String>, String> {
    let body = build_soap_envelope(service_type, action, args);
    let response = client
        .post(endpoint)
        .header(reqwest::header::CONTENT_TYPE, "text/xml; charset=\"utf-8\"")
        .header("SOAPACTION", format!("\"{service_type}#{action}\""))
        .body(body)
        .send()
        .await
        .map_err(|error| format!("SOAP request failed: {error}"))?;
    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|error| format!("SOAP response failed: {error}"))?;
    let label = match status.canonical_reason() {
        Some(reason) => format!("{} {}", status.as_u16(), reason),
        None => status.as_u16().to_string(),
    };
    parse_soap_response(&text, action, status.is_success(), &label)
}

/// Start DLNA playback and wait for the renderer to report completion.
pub async fn play(device: &DlnaDevice, media: &Value) -> Result<(), String> {
    let content_id = media
        .get("contentId")
        .or_else(|| media.get("url"))
        .and_then(Value::as_str)
        .unwrap_or_default();
    if content_id.is_empty() {
        return Err("Invalid media contentId for DLNA playback".into());
    }

    let client = http_client();
    let metadata = build_didl_lite_metadata(media);
    soap_request(
        &client,
        &device.control_url,
        &device.service_type,
        "SetAVTransportURI",
        &[
            ("InstanceID", "0".to_string()),
            ("CurrentURI", content_id.to_string()),
            ("CurrentURIMetaData", metadata),
        ],
    )
    .await?;

    soap_request(
        &client,
        &device.control_url,
        &device.service_type,
        "Play",
        &[("InstanceID", "0".to_string()), ("Speed", "1".to_string())],
    )
    .await?;

    wait_for_completion(&client, device).await
}

async fn transport_state(client: &reqwest::Client, device: &DlnaDevice) -> Result<String, String> {
    let response = soap_request(
        client,
        &device.control_url,
        &device.service_type,
        "GetTransportInfo",
        &[("InstanceID", "0".to_string())],
    )
    .await?;
    response
        .get("CurrentTransportState")
        .cloned()
        .filter(|state| !state.is_empty())
        .ok_or_else(|| "DLNA transport state is unavailable".to_string())
}

async fn wait_for_completion(client: &reqwest::Client, device: &DlnaDevice) -> Result<(), String> {
    let mut failed_polls = 0;
    loop {
        match transport_state(client, device).await {
            Ok(state) => {
                failed_polls = 0;
                if state == "STOPPED" || state == "NO_MEDIA_PRESENT" {
                    return Ok(());
                }
            }
            Err(_) => {
                failed_polls += 1;
                if failed_polls >= 2 {
                    return Ok(());
                }
            }
        }
        tokio::time::sleep(POLL_INTERVAL).await;
    }
}

/// Stop playback on a DLNA renderer.
pub async fn stop(device: &DlnaDevice) -> Result<(), String> {
    let client = http_client();
    soap_request(
        &client,
        &device.control_url,
        &device.service_type,
        "Stop",
        &[("InstanceID", "0".to_string())],
    )
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const DESCRIPTION: &str = r#"<?xml version="1.0"?>
<root xmlns="urn:schemas-upnp-org:device-1-0">
  <specVersion><major>1</major><minor>0</minor></specVersion>
  <URLBase>http://192.168.1.40:1400/</URLBase>
  <device>
    <deviceType>urn:schemas-upnp-org:device:MediaRenderer:1</deviceType>
    <friendlyName>Living Room TV</friendlyName>
    <UDN>uuid:1234-ABCD-5678</UDN>
    <serviceList>
      <service>
        <serviceType>urn:schemas-upnp-org:service:RenderingControl:1</serviceType>
        <controlURL>/upnp/control/RenderingControl1</controlURL>
      </service>
      <service>
        <serviceType>urn:schemas-upnp-org:service:AVTransport:1</serviceType>
        <controlURL>/upnp/control/AVTransport1</controlURL>
      </service>
    </serviceList>
  </device>
</root>"#;

    #[test]
    fn parses_a_dlna_device_description() {
        let device = parse_description(DESCRIPTION, "http://192.168.1.40:1400/desc.xml").unwrap();
        assert_eq!(device.friendly_name, "Living Room TV");
        assert_eq!(device.host, "192.168.1.40");
        assert_eq!(
            device.control_url,
            "http://192.168.1.40:1400/upnp/control/AVTransport1"
        );
        assert_eq!(
            device.service_type,
            "urn:schemas-upnp-org:service:AVTransport:1"
        );
        assert_eq!(device.device_id, "1234-abcd-5678");
    }

    #[test]
    fn finds_embedded_av_transport_and_normalizes_control_url_id() {
        let xml = r#"<root>
          <device>
            <friendlyName>Bedroom</friendlyName>
            <deviceList><device>
              <serviceList><service>
                <serviceType>urn:schemas-upnp-org:service:AVTransport:2</serviceType>
                <controlURL>/ctl</controlURL>
              </service></serviceList>
            </device></deviceList>
          </device>
        </root>"#;
        let device = parse_description(xml, "http://10.0.0.5:9000/device.xml").unwrap();
        assert_eq!(device.control_url, "http://10.0.0.5:9000/ctl");
        assert_eq!(device.device_id, "http://10.0.0.5:9000/ctl");
    }

    #[test]
    fn rejects_descriptions_without_av_transport() {
        let xml = r#"<root><device><friendlyName>TV</friendlyName><serviceList><service>
          <serviceType>urn:schemas-upnp-org:service:RenderingControl:1</serviceType>
          <controlURL>/rc</controlURL>
        </service></serviceList></device></root>"#;
        assert!(parse_description(xml, "http://10.0.0.5/desc.xml").is_none());
    }

    #[test]
    fn builds_didl_lite_metadata() {
        let media = json!({
            "contentId": "http://192.168.1.20:9000/stream?x=1&y=2",
            "contentType": "video/x-matroska",
            "metadata": {
                "episodeTitle": "Episode 1",
                "seriesTitle": "Frieren",
                "subtitle": "A <test> & more",
                "episode": 1,
                "episodeNumber": "1",
                "posterUrl": "http://example.com/a.jpg"
            }
        });
        let metadata = build_didl_lite_metadata(&media);
        assert_eq!(
            metadata,
            "<?xml version=\"1.0\" encoding=\"utf-8\"?><DIDL-Lite xmlns=\"urn:schemas-upnp-org:metadata-1-0/DIDL-Lite/\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:upnp=\"urn:schemas-upnp-org:metadata-1-0/upnp/\"><item id=\"0\" parentID=\"-1\" restricted=\"1\"><dc:title>Episode 1</dc:title><upnp:class>object.item.videoItem</upnp:class><upnp:album>Frieren</upnp:album><upnp:longDescription>A &lt;test&gt; &amp; more</upnp:longDescription><dc:description>Episode 1</dc:description><upnp:genre>1</upnp:genre><upnp:episodeNumber>1</upnp:episodeNumber><upnp:albumArtURI>http://example.com/a.jpg</upnp:albumArtURI><res protocolInfo=\"http-get:*:video/x-matroska:*\">http://192.168.1.20:9000/stream?x=1&amp;y=2</res></item></DIDL-Lite>"
        );
    }

    #[test]
    fn builds_soap_envelopes() {
        let envelope = build_soap_envelope(
            "urn:schemas-upnp-org:service:AVTransport:1",
            "Play",
            &[("InstanceID", "0".to_string()), ("Speed", "1".to_string())],
        );
        assert_eq!(
            envelope,
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\"><s:Body><u:Play xmlns:u=\"urn:schemas-upnp-org:service:AVTransport:1\"><InstanceID>0</InstanceID><Speed>1</Speed></u:Play></s:Body></s:Envelope>"
        );
    }

    #[test]
    fn parses_soap_action_responses_and_faults() {
        let response = r#"<?xml version="1.0"?>
          <s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/">
            <s:Body>
              <u:GetTransportInfoResponse xmlns:u="urn:schemas-upnp-org:service:AVTransport:1">
                <CurrentTransportState>PLAYING</CurrentTransportState>
                <CurrentTransportStatus>OK</CurrentTransportStatus>
              </u:GetTransportInfoResponse>
            </s:Body>
          </s:Envelope>"#;
        let fields = parse_soap_response(response, "GetTransportInfo", true, "200 OK").unwrap();
        assert_eq!(fields.get("CurrentTransportState").unwrap(), "PLAYING");

        let fault = r#"<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Body><s:Fault>
          <faultstring>Invalid Action</faultstring>
          <detail><UPnPError><errorCode>401</errorCode><errorDescription>Invalid Action</errorDescription></UPnPError></detail>
        </s:Fault></s:Body></s:Envelope>"#;
        let error =
            parse_soap_response(fault, "Play", false, "500 Internal Server Error").unwrap_err();
        assert_eq!(error, "Invalid Action");

        let upnp_fault = r#"<Envelope><Body><Fault><detail><UPnPError><errorCode>714</errorCode><errorDescription>Illegal MIME-type</errorDescription></UPnPError></detail></Fault></Body></Envelope>"#;
        let error =
            parse_soap_response(upnp_fault, "SetAVTransportURI", true, "200 OK").unwrap_err();
        assert_eq!(error, "714: Illegal MIME-type");
    }

    #[tokio::test]
    async fn plays_and_polls_a_mock_renderer() {
        use std::sync::{Arc, Mutex};

        use axum::extract::State;
        use axum::http::HeaderMap;
        use axum::routing::post;
        use axum::Router;

        #[derive(Clone, Default)]
        struct MockState {
            bodies: Arc<Mutex<Vec<(String, String)>>>,
        }

        // Return raw XML via a plain handler.
        async fn av_transport_raw(
            State(state): State<MockState>,
            headers: HeaderMap,
            body: String,
        ) -> axum::response::Response {
            let action = headers
                .get("soapaction")
                .and_then(|value| value.to_str().ok())
                .and_then(|value| value.rsplit('#').next())
                .map(|value| value.trim_matches('"').to_string())
                .unwrap_or_default();
            state.bodies.lock().unwrap().push((action.clone(), body));
            let xml = match action.as_str() {
                "GetTransportInfo" => {
                    r#"<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Body><u:GetTransportInfoResponse xmlns:u="urn:schemas-upnp-org:service:AVTransport:1"><CurrentTransportState>NO_MEDIA_PRESENT</CurrentTransportState></u:GetTransportInfoResponse></s:Body></s:Envelope>"#
                }
                _ => {
                    r#"<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Body><u:ActionResponse xmlns:u="urn:schemas-upnp-org:service:AVTransport:1"/></s:Body></s:Envelope>"#
                }
            };
            let mut response = axum::response::Response::new(axum::body::Body::from(xml));
            response.headers_mut().insert(
                axum::http::header::CONTENT_TYPE,
                axum::http::HeaderValue::from_static("text/xml; charset=\"utf-8\""),
            );
            response
        }

        let state = MockState::default();
        let app = Router::new()
            .route("/ctl", post(av_transport_raw))
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });

        let device = DlnaDevice {
            friendly_name: "Mock".into(),
            host: "127.0.0.1".into(),
            control_url: format!("http://{addr}/ctl"),
            service_type: "urn:schemas-upnp-org:service:AVTransport:1".into(),
            device_id: "mock".into(),
        };
        let media = json!({
            "contentId": "http://192.168.1.20:9000/movie.mkv",
            "contentType": "video/x-matroska",
            "metadata": { "episodeTitle": "Episode" }
        });
        play(&device, &media).await.unwrap();
        let bodies = state.bodies.lock().unwrap().clone();
        let actions: Vec<_> = bodies.iter().map(|(action, _)| action.as_str()).collect();
        assert_eq!(
            actions,
            vec!["SetAVTransportURI", "Play", "GetTransportInfo"]
        );
        assert!(bodies[0]
            .1
            .contains("<CurrentURI>http://192.168.1.20:9000/movie.mkv</CurrentURI>"));
        assert!(bodies[0]
            .1
            .contains("&lt;upnp:class&gt;object.item.videoItem&lt;/upnp:class&gt;"));
        assert!(bodies[1].1.contains("<Speed>1</Speed>"));

        stop(&device).await.unwrap();
        assert_eq!(state.bodies.lock().unwrap().last().unwrap().0, "Stop");
    }
}
