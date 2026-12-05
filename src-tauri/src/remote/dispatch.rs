//! Minimal abslink message dispatcher.
//!
//! The browser client (`interface/src/lib/modules/remote.ts`) proxies a root
//! object and sends `{ id, type, path, argumentList, markerID }` messages. This
//! module handles the subset the remote host needs: `APPLY` for methods,
//! `GET`/`RELEASE` as no-ops, and `HANDLER`/`throw` responses for errors.

use async_trait::async_trait;
use serde_json::{json, Value};

/// Backend object exposed over an abslink channel.
#[async_trait]
pub trait RemoteApi: Send + Sync {
    async fn call(&self, path: &[String], args: Vec<Value>) -> Result<Value, String>;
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

fn unwrap_wire(wire: &Value) -> Result<Value, String> {
    match wire.get("type").and_then(Value::as_str) {
        Some("RAW") => Ok(wire.get("value").cloned().unwrap_or(Value::Null)),
        Some(other) => Err(format!("Unsupported wire value type: {other}")),
        None => Err("Invalid wire value".into()),
    }
}

pub async fn dispatch<A: RemoteApi + ?Sized>(api: &A, message: Value) -> Value {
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
                .map(|items| items.iter().map(unwrap_wire).collect::<Result<Vec<_>, _>>())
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

    struct Echo;

    #[async_trait]
    impl RemoteApi for Echo {
        async fn call(&self, path: &[String], args: Vec<Value>) -> Result<Value, String> {
            match path {
                [method] if method == "echo" => Ok(args.into_iter().next().unwrap_or(Value::Null)),
                [method] if method == "fail" => Err("boom".into()),
                _ => Err(format!("Unknown method: {}", path.join("."))),
            }
        }
    }

    #[tokio::test]
    async fn applies_a_method_and_returns_raw_value() {
        let response = dispatch(
            &Echo,
            json!({
                "id": "1",
                "type": "APPLY",
                "path": ["echo"],
                "argumentList": [{ "type": "RAW", "value": { "hello": "world" } }]
            }),
        )
        .await;

        assert_eq!(response["id"], "1");
        assert_eq!(response["type"], "RAW");
        assert_eq!(response["value"], json!({ "hello": "world" }));
    }

    #[tokio::test]
    async fn returns_a_throw_handler_for_errors() {
        let response = dispatch(
            &Echo,
            json!({ "id": "2", "type": "APPLY", "path": ["fail"], "argumentList": [] }),
        )
        .await;

        assert_eq!(response["type"], "HANDLER");
        assert_eq!(response["name"], "throw");
        assert_eq!(response["value"]["isError"], true);
        assert_eq!(response["value"]["value"]["message"], "boom");
    }

    #[tokio::test]
    async fn handles_get_and_release_as_noops() {
        for kind in ["GET", "RELEASE"] {
            let response = dispatch(&Echo, json!({ "id": "3", "type": kind })).await;
            assert_eq!(response["type"], "RAW");
            assert!(response["value"].is_null());
        }
    }

    #[tokio::test]
    async fn rejects_handler_wire_values() {
        let response = dispatch(
            &Echo,
            json!({
                "id": "4",
                "type": "APPLY",
                "path": ["echo"],
                "argumentList": [{ "type": "HANDLER", "name": "proxy", "value": 1 }]
            }),
        )
        .await;

        assert_eq!(response["name"], "throw");
        assert!(response["value"]["value"]["message"]
            .as_str()
            .unwrap()
            .contains("Unsupported wire value type"));
    }
}
