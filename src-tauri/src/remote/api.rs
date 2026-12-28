//! Torrent backend exposed over an abslink channel.
//!
//! Method names and argument order match the `TorrentClient` type in
//! `interface/src/lib/modules/remote.ts`, so the browser UI can use a remote
//! host through the same proxy as a message-port backend.

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::security::{validate_infohash, validate_remote_fetch_url};
use crate::torrent::{TorrentBackend, TorrentSource};

use super::dispatch::{RemoteApi, RemoteArg};

pub struct TorrentRemoteApi {
    backend: std::sync::Arc<dyn TorrentBackend>,
}

impl TorrentRemoteApi {
    pub fn new(backend: std::sync::Arc<dyn TorrentBackend>) -> Self {
        Self { backend }
    }
}

fn to_json<T: serde::Serialize>(value: T) -> Result<Value, String> {
    serde_json::to_value(value).map_err(|error| format!("Failed to encode response: {error}"))
}

fn value_arg<'a>(args: &'a [RemoteArg], index: usize, name: &str) -> Result<&'a Value, String> {
    args.get(index)
        .and_then(RemoteArg::value)
        .ok_or_else(|| format!("Missing or invalid {name}"))
}

fn string_arg(args: &[RemoteArg], index: usize, name: &str) -> Result<String, String> {
    value_arg(args, index, name)?
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| format!("Missing or invalid {name}"))
}

fn usize_arg(args: &[RemoteArg], index: usize, name: &str) -> Result<usize, String> {
    value_arg(args, index, name)?
        .as_u64()
        .map(|value| value as usize)
        .ok_or_else(|| format!("Missing or invalid {name}"))
}

fn i64_arg(args: &[RemoteArg], index: usize, name: &str) -> Result<i64, String> {
    value_arg(args, index, name)?
        .as_i64()
        .ok_or_else(|| format!("Missing or invalid {name}"))
}

fn callback_arg(
    args: &[RemoteArg],
    index: usize,
    name: &str,
) -> Result<super::dispatch::ProxyCallback, String> {
    args.get(index)
        .and_then(RemoteArg::callback)
        .cloned()
        .ok_or_else(|| format!("Missing or invalid {name}"))
}

fn hashes_arg(args: &[RemoteArg]) -> Result<Vec<String>, String> {
    let hashes: Vec<String> = args
        .first()
        .and_then(RemoteArg::value)
        .and_then(Value::as_array)
        .ok_or_else(|| "Missing or invalid hashes".to_string())?
        .iter()
        .map(|value| {
            value
                .as_str()
                .map(str::to_string)
                .ok_or_else(|| "Invalid hash".to_string())
        })
        .collect::<Result<_, _>>()?;
    for hash in &hashes {
        validate_infohash(hash)?;
    }
    Ok(hashes)
}

/// Accept `Uint8Array` values that were JSON-encoded as `{ "0": n, ... }`.
fn normalize_bytes(value: &Value) -> Value {
    let Value::Object(map) = value else {
        return value.clone();
    };
    if map.is_empty() || !map.keys().all(|key| key.parse::<usize>().is_ok()) {
        return value.clone();
    }
    let mut items: Vec<(usize, u64)> = Vec::with_capacity(map.len());
    for (key, item) in map {
        let Ok(index) = key.parse::<usize>() else {
            return value.clone();
        };
        let Some(byte) = item.as_u64() else {
            return value.clone();
        };
        items.push((index, byte));
    }
    items.sort_by_key(|(index, _)| *index);
    if items
        .iter()
        .enumerate()
        .any(|(expected, (index, _))| expected != *index)
    {
        return value.clone();
    }
    Value::Array(items.into_iter().map(|(_, byte)| json!(byte)).collect())
}

#[async_trait]
impl RemoteApi for TorrentRemoteApi {
    async fn call(&self, path: &[String], args: Vec<RemoteArg>) -> Result<Value, String> {
        let backend = &self.backend;
        match path {
            [method] if method == "checkAvailableSpace" => {
                let path = args
                    .first()
                    .and_then(RemoteArg::value)
                    .and_then(Value::as_str);
                to_json(backend.check_available_space(path).await?)
            }
            [method] if method == "checkIncomingConnections" => {
                let port = args
                    .first()
                    .and_then(RemoteArg::value)
                    .and_then(Value::as_u64)
                    .ok_or_else(|| "Missing or invalid port".to_string())?
                    as u16;
                to_json(backend.check_incoming_connections(port).await?)
            }
            [method] if method == "scrape" => {
                let hashes = hashes_arg(&args)?;
                to_json(backend.update_peer_counts(&hashes).await?)
            }
            [method] if method == "playTorrent" => {
                let source =
                    TorrentSource::from_json(&normalize_bytes(value_arg(&args, 0, "torrent")?))?;
                let media_id = i64_arg(&args, 1, "mediaId")?;
                let episode = i64_arg(&args, 2, "episode")?;
                let background = args
                    .get(4)
                    .and_then(RemoteArg::value)
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                let folder_name = args
                    .get(5)
                    .and_then(RemoteArg::value)
                    .and_then(Value::as_str)
                    .map(str::to_string);
                to_json(
                    backend
                        .add_torrent(source, media_id, episode, background, folder_name)
                        .await?,
                )
            }
            [method] if method == "rescanTorrents" => {
                backend.rescan_torrents(&hashes_arg(&args)?).await?;
                Ok(Value::Null)
            }
            [method] if method == "deleteTorrents" => {
                backend.delete_torrents(&hashes_arg(&args)?).await?;
                Ok(Value::Null)
            }
            [method] if method == "removeBackgroundTorrents" => {
                backend
                    .remove_background_torrents(&hashes_arg(&args)?)
                    .await?;
                Ok(Value::Null)
            }
            [method] if method == "library" => to_json(backend.library().await?),
            [method] if method == "cached" => to_json(backend.cached_torrents().await?),
            [method] if method == "activeTorrents" => to_json(backend.active_torrents().await?),
            [method] if method == "torrentInfo" => {
                let hash = string_arg(&args, 0, "hash")?;
                validate_infohash(&hash)?;
                to_json(backend.torrent_info(&hash).await?)
            }
            [method] if method == "fileInfo" => {
                let hash = string_arg(&args, 0, "hash")?;
                validate_infohash(&hash)?;
                to_json(backend.file_info(&hash).await?)
            }
            [method] if method == "peerInfo" => {
                let hash = string_arg(&args, 0, "hash")?;
                validate_infohash(&hash)?;
                to_json(backend.peer_info(&hash).await?)
            }
            [method] if method == "trackers" => {
                let hash = string_arg(&args, 0, "hash")?;
                validate_infohash(&hash)?;
                to_json(backend.trackers(&hash).await?)
            }
            [method] if method == "protocolStatus" => {
                let hash = string_arg(&args, 0, "hash")?;
                validate_infohash(&hash)?;
                to_json(backend.protocol_status(&hash).await?)
            }
            [method] if method == "createNZBWebSeed" => {
                let hash = string_arg(&args, 0, "hash")?;
                let url = string_arg(&args, 1, "url")?;
                validate_infohash(&hash)?;
                validate_remote_fetch_url(&url)?;
                backend.create_nzb(&hash, &url).await?;
                Ok(Value::Null)
            }
            [method] if method == "createHTTPWebSeed" => {
                let hash = string_arg(&args, 0, "hash")?;
                let url = string_arg(&args, 1, "url")?;
                validate_infohash(&hash)?;
                validate_remote_fetch_url(&url)?;
                let authorization = args
                    .get(2)
                    .and_then(RemoteArg::value)
                    .and_then(Value::as_str);
                let file_index = args
                    .get(3)
                    .and_then(RemoteArg::value)
                    .and_then(Value::as_u64)
                    .map(|v| v as usize);
                let rate_limit = args
                    .get(4)
                    .and_then(RemoteArg::value)
                    .and_then(Value::as_u64);
                backend
                    .create_http_webseed(&hash, &url, authorization, file_index, rate_limit)
                    .await?;
                Ok(Value::Null)
            }
            [namespace, method] if namespace == "attachments" && method == "attachments" => {
                let hash = string_arg(&args, 0, "hash")?;
                let id = usize_arg(&args, 1, "id")?;
                validate_infohash(&hash)?;
                to_json(backend.attachments(&hash, id).await?)
            }
            [namespace, method] if namespace == "attachments" && method == "tracks" => {
                let hash = string_arg(&args, 0, "hash")?;
                let id = usize_arg(&args, 1, "id")?;
                validate_infohash(&hash)?;
                to_json(backend.tracks(&hash, id).await?)
            }
            [namespace, method] if namespace == "attachments" && method == "chapters" => {
                let hash = string_arg(&args, 0, "hash")?;
                let id = usize_arg(&args, 1, "id")?;
                validate_infohash(&hash)?;
                to_json(backend.chapters(&hash, id).await?)
            }
            [namespace, method] if namespace == "attachments" && method == "subtitle" => {
                let hash = string_arg(&args, 0, "hash")?;
                let id = usize_arg(&args, 1, "id")?;
                validate_infohash(&hash)?;
                let callback = callback_arg(&args, 2, "subtitle callback")?;
                let subscription = backend.subtitle_stream(&hash, id).await?;

                for cue in subscription.cues {
                    let track = cue.track_number;
                    if let Ok(payload) = serde_json::to_value(&cue) {
                        callback.call(vec![payload, json!(track)]).await?;
                    }
                }

                let mut receiver = subscription.receiver;
                tauri::async_runtime::spawn(async move {
                    loop {
                        match receiver.recv().await {
                            Ok(cue) => {
                                let track = cue.track_number;
                                let Ok(payload) = serde_json::to_value(&cue) else {
                                    continue;
                                };
                                if callback.call(vec![payload, json!(track)]).await.is_err() {
                                    break;
                                }
                            }
                            Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                            Err(_) => break,
                        }
                    }
                });

                Ok(Value::Null)
            }
            [method] if method == "errors" => {
                Err("Error subscriptions over remote access are not supported yet".into())
            }
            [method]
                if method == "listenDisplay"
                    || method == "playDisplay"
                    || method == "closeDisplay" =>
            {
                Err("Casting over remote access is not supported yet".into())
            }
            _ => Err(format!("Unknown method: {}", path.join("."))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::torrent::StubTorrentBackend;

    fn api() -> TorrentRemoteApi {
        TorrentRemoteApi::new(std::sync::Arc::new(StubTorrentBackend))
    }

    #[tokio::test]
    async fn serves_library_and_rejects_unknown_methods() {
        let value = api().call(&["library".to_string()], vec![]).await.unwrap();
        assert!(value.as_array().unwrap().is_empty());

        let error = api().call(&["nope".to_string()], vec![]).await.unwrap_err();
        assert!(error.contains("Unknown method"));
    }

    #[tokio::test]
    async fn validates_hashes_and_urls() {
        let error = api()
            .call(
                &["torrentInfo".to_string()],
                vec![RemoteArg::Value(json!("not-a-hash"))],
            )
            .await
            .unwrap_err();
        assert!(error.to_lowercase().contains("hash") || error.contains("Invalid"));

        let error = api()
            .call(
                &["createNZBWebSeed".to_string()],
                vec![
                    RemoteArg::Value(json!("a".repeat(40))),
                    RemoteArg::Value(json!("file:///etc/passwd")),
                ],
            )
            .await
            .unwrap_err();
        assert!(error.to_lowercase().contains("url") || error.contains("scheme"));
    }

    #[test]
    fn normalizes_json_encoded_byte_arrays() {
        let value = json!({ "0": 1, "2": 3, "1": 2 });
        assert_eq!(normalize_bytes(&value), json!([1, 2, 3]));
        assert_eq!(normalize_bytes(&json!({ "a": 1 })), json!({ "a": 1 }));
        assert_eq!(normalize_bytes(&json!("text")), json!("text"));
    }
}
