//! Minimal abslink message dispatcher.
//!
//! The browser client (`interface/src/lib/modules/remote.ts`) proxies a root
//! object and sends `{ id, type, path, argumentList, markerID }` messages. This
//! module handles the subset the remote host needs: `APPLY` for methods,
//! `GET`/`RELEASE` as no-ops, `HANDLER`/`throw` responses for errors, and
//! `HANDLER`/`proxy` arguments as callbacks back into the client.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio::sync::oneshot;

use super::channel::Channel;

/// How long a host waits for the client to answer a proxied callback.
const CALLBACK_TIMEOUT: Duration = Duration::from_secs(30);

type PendingCallbacks = Arc<Mutex<HashMap<String, oneshot::Sender<Result<Value, String>>>>>;

/// Pending responses for callback calls initiated by the host.
#[derive(Clone, Default)]
pub struct CallbackRegistry {
    pending: PendingCallbacks,
}

impl CallbackRegistry {
    fn register(&self, id: String) -> oneshot::Receiver<Result<Value, String>> {
        let (sender, receiver) = oneshot::channel();
        self.pending
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .insert(id, sender);
        receiver
    }

    /// Resolve a response posted by the client. Returns whether `message` was
    /// a response to a pending callback call.
    pub fn resolve(&self, message: &Value) -> bool {
        let Some(id) = message.get("id").and_then(Value::as_str) else {
            return false;
        };
        let sender = self
            .pending
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .remove(id);
        let Some(sender) = sender else {
            return false;
        };

        let result = match message.get("type").and_then(Value::as_str) {
            Some("RAW") => Ok(message.get("value").cloned().unwrap_or(Value::Null)),
            Some("HANDLER") if message.get("name").and_then(Value::as_str) == Some("throw") => {
                let error = message
                    .pointer("/value/value/message")
                    .and_then(Value::as_str)
                    .unwrap_or("Callback failed");
                Err(error.to_string())
            }
            _ => Err("Invalid callback response".into()),
        };
        let _ = sender.send(result);
        true
    }
}

/// A callback passed from the browser client, callable from the host.
#[derive(Clone)]
pub struct ProxyCallback {
    marker_id: Value,
    channel: Arc<Channel>,
    callbacks: CallbackRegistry,
}

impl ProxyCallback {
    fn new(marker_id: Value, channel: Arc<Channel>, callbacks: CallbackRegistry) -> Self {
        Self {
            marker_id,
            channel,
            callbacks,
        }
    }

    /// Invoke the client function with JSON arguments and await its result.
    pub async fn call(&self, args: Vec<Value>) -> Result<Value, String> {
        let id = format!("{:016x}", rand::random::<u64>());
        let receiver = self.callbacks.register(id.clone());
        let argument_list: Vec<Value> = args
            .into_iter()
            .map(|value| json!({ "type": "RAW", "value": value }))
            .collect();

        self.channel.post(&json!({
            "id": id,
            "type": "APPLY",
            "path": [],
            "argumentList": argument_list,
            "markerID": self.marker_id,
        }))?;

        match tokio::time::timeout(CALLBACK_TIMEOUT, receiver).await {
            Ok(Ok(result)) => result,
            Ok(Err(_)) => Err("Callback was dropped".into()),
            Err(_) => Err("Callback timed out".into()),
        }
    }
}

/// One argument of an abslink `APPLY` message.
#[derive(Clone)]
pub enum RemoteArg {
    Value(Value),
    Callback(ProxyCallback),
}

impl RemoteArg {
    pub fn value(&self) -> Option<&Value> {
        match self {
            Self::Value(value) => Some(value),
            Self::Callback(_) => None,
        }
    }

    pub fn callback(&self) -> Option<&ProxyCallback> {
        match self {
            Self::Callback(callback) => Some(callback),
            Self::Value(_) => None,
        }
    }

    pub fn into_value(self) -> Result<Value, String> {
        match self {
            Self::Value(value) => Ok(value),
            Self::Callback(_) => Err("Expected a value, got a callback".into()),
        }
    }
}

/// Backend object exposed over an abslink channel.
#[async_trait]
pub trait RemoteApi: Send + Sync {
    async fn call(&self, path: &[String], args: Vec<RemoteArg>) -> Result<Value, String>;
}

fn raw(id: &Value, value: Value) -> Value {
    json!({ "id": id, "type": "RAW", "value": value })
}

fn thrown(id: &Value, message: &str) -> Value {
    json!({
        "id": id,
        "type": "HANDLER",
        "name": "throw",
        "value": {
            "isError": true,
            "value": { "name": "Error", "message": message }
        }
    })
}

fn unwrap_wire(
    wire: &Value,
    channel: &Arc<Channel>,
    callbacks: &CallbackRegistry,
) -> Result<RemoteArg, String> {
    match wire.get("type").and_then(Value::as_str) {
        Some("RAW") => Ok(RemoteArg::Value(
            wire.get("value").cloned().unwrap_or(Value::Null),
        )),
        Some("HANDLER") => match wire.get("name").and_then(Value::as_str) {
            Some("proxy") => Ok(RemoteArg::Callback(ProxyCallback::new(
                wire.get("value").cloned().unwrap_or(Value::Null),
                Arc::clone(channel),
                callbacks.clone(),
            ))),
            Some("throw") => Err(wire
                .pointer("/value/value/message")
                .and_then(Value::as_str)
                .unwrap_or("Client threw an error")
                .to_string()),
            Some(other) => Err(format!("Unsupported transfer handler: {other}")),
            None => Err("Invalid handler wire value".into()),
        },
        Some(other) => Err(format!("Unsupported wire value type: {other}")),
        None => Err("Invalid wire value".into()),
    }
}

pub async fn dispatch<A: RemoteApi + ?Sized>(
    api: &A,
    message: Value,
    channel: &Arc<Channel>,
    callbacks: &CallbackRegistry,
) -> Value {
    let id = message.get("id").cloned().unwrap_or(Value::Null);
    let kind = message
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let path: Vec<String> = message
        .get("path")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(|item| item.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();

    match kind {
        "APPLY" => {
            let arguments = match message
                .get("argumentList")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .map(|item| unwrap_wire(item, channel, callbacks))
                        .collect::<Result<Vec<_>, _>>()
                })
                .unwrap_or_else(|| Ok(Vec::new()))
            {
                Ok(arguments) => arguments,
                Err(error) => return thrown(&id, &error),
            };

            match api.call(&path, arguments).await {
                Ok(value) => raw(&id, value),
                Err(error) => thrown(&id, &error),
            }
        }
        "GET" | "RELEASE" => raw(&id, Value::Null),
        other => thrown(&id, &format!("Unsupported abslink message type: {other}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const HOST_KEY: &str = "00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff";
    const SESSION: &str = "123e4567-e89b-12d3-a456-426614174000";

    struct Echo;

    #[async_trait]
    impl RemoteApi for Echo {
        async fn call(&self, path: &[String], args: Vec<RemoteArg>) -> Result<Value, String> {
            match path {
                [method] if method == "echo" => Ok(args
                    .into_iter()
                    .next()
                    .map(RemoteArg::into_value)
                    .transpose()?
                    .unwrap_or(Value::Null)),
                [method] if method == "fail" => Err("boom".into()),
                [method] if method == "invoke" => {
                    let callback = args
                        .first()
                        .and_then(RemoteArg::callback)
                        .ok_or("missing callback")?;
                    callback.call(vec![json!("from-host")]).await
                }
                _ => Err(format!("Unknown method: {}", path.join("."))),
            }
        }
    }

    fn channel() -> (Arc<Channel>, tokio::sync::broadcast::Receiver<String>) {
        let channel = Arc::new(Channel::new(HOST_KEY, SESSION).unwrap());
        let receiver = channel.subscribe();
        (channel, receiver)
    }

    #[tokio::test]
    async fn applies_a_method_and_returns_raw_value() {
        let (channel, _) = channel();
        let response = dispatch(
            &Echo,
            json!({
                "id": "1",
                "type": "APPLY",
                "path": ["echo"],
                "argumentList": [{ "type": "RAW", "value": { "hello": "world" } }]
            }),
            &channel,
            &CallbackRegistry::default(),
        )
        .await;

        assert_eq!(response["id"], "1");
        assert_eq!(response["type"], "RAW");
        assert_eq!(response["value"], json!({ "hello": "world" }));
    }

    #[tokio::test]
    async fn returns_a_throw_handler_for_errors() {
        let (channel, _) = channel();
        let response = dispatch(
            &Echo,
            json!({ "id": "2", "type": "APPLY", "path": ["fail"], "argumentList": [] }),
            &channel,
            &CallbackRegistry::default(),
        )
        .await;

        assert_eq!(response["type"], "HANDLER");
        assert_eq!(response["name"], "throw");
        assert_eq!(response["value"]["isError"], true);
        assert_eq!(response["value"]["value"]["message"], "boom");
    }

    #[tokio::test]
    async fn handles_get_and_release_as_noops() {
        let (channel, _) = channel();
        for kind in ["GET", "RELEASE"] {
            let response = dispatch(
                &Echo,
                json!({ "id": "3", "type": kind }),
                &channel,
                &CallbackRegistry::default(),
            )
            .await;
            assert_eq!(response["type"], "RAW");
            assert!(response["value"].is_null());
        }
    }

    #[tokio::test]
    async fn rejects_unknown_handlers() {
        let (channel, _) = channel();
        let response = dispatch(
            &Echo,
            json!({
                "id": "4",
                "type": "APPLY",
                "path": ["echo"],
                "argumentList": [{ "type": "HANDLER", "name": "other", "value": 1 }]
            }),
            &channel,
            &CallbackRegistry::default(),
        )
        .await;

        assert_eq!(response["name"], "throw");
        assert!(response["value"]["value"]["message"]
            .as_str()
            .unwrap()
            .contains("Unsupported transfer handler"));
    }

    #[tokio::test]
    async fn invokes_a_client_callback_through_the_channel() {
        let (channel, mut receiver) = channel();
        let callbacks = CallbackRegistry::default();

        let task = tokio::spawn({
            let channel = Arc::clone(&channel);
            let callbacks = callbacks.clone();
            async move {
                dispatch(
                    &Echo,
                    json!({
                        "id": "5",
                        "type": "APPLY",
                        "path": ["invoke"],
                        "argumentList": [{ "type": "HANDLER", "name": "proxy", "value": 7 }]
                    }),
                    &channel,
                    &callbacks,
                )
                .await
            }
        });

        let payload = receiver.recv().await.unwrap();
        let plaintext = channel.decrypt(&base64_decode(&payload)).unwrap();
        let message: Value = serde_json::from_slice(&plaintext).unwrap();
        assert_eq!(message["type"], "APPLY");
        assert_eq!(message["markerID"], 7);
        assert_eq!(message["argumentList"][0]["value"], "from-host");

        let id = message["id"].as_str().unwrap();
        assert!(callbacks.resolve(&json!({ "id": id, "type": "RAW", "value": 42 })));

        let response = task.await.unwrap();
        assert_eq!(response["value"], 42);
    }

    fn base64_decode(payload: &str) -> Vec<u8> {
        use base64::Engine;
        base64::engine::general_purpose::STANDARD
            .decode(payload)
            .unwrap()
    }
}
