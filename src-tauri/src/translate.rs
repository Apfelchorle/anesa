//! Subtitle translation through Google's keyless endpoint. Done natively to avoid CORS.

use std::time::Duration;

use serde_json::Value;

const ENDPOINT: &str = "https://translate.googleapis.com/translate_a/single";
const MAX_TEXT: usize = 8_000;

fn valid_language(code: &str) -> bool {
    !code.is_empty() && code.len() <= 8 && code.chars().all(|c| c.is_ascii_alphabetic() || c == '-')
}

fn parse(data: &Value, romanize: bool) -> String {
    let index = if romanize { 3 } else { 0 };
    data.get(0)
        .and_then(Value::as_array)
        .map(|segments| {
            segments
                .iter()
                .filter_map(|s| s.get(index).and_then(Value::as_str))
                .collect()
        })
        .unwrap_or_default()
}

#[tauri::command]
pub async fn translate_text(
    text: String,
    source: String,
    target: String,
    mode: String,
) -> Result<String, String> {
    if text.is_empty() || text.chars().count() > MAX_TEXT {
        return Err("Text is empty or too long".into());
    }
    if !valid_language(&source) || !valid_language(&target) {
        return Err("Invalid language code".into());
    }
    let romanize = mode == "romanize";
    let url = reqwest::Url::parse_with_params(
        ENDPOINT,
        [
            ("client", "gtx"),
            ("sl", source.as_str()),
            ("tl", target.as_str()),
            ("dt", if romanize { "rm" } else { "t" }),
        ],
    )
    .map_err(|e| e.to_string())?;
    // the text goes in the body, as a long chunk would not fit in the URL
    let form = reqwest::Url::parse_with_params(ENDPOINT, [("q", text.as_str())])
        .map_err(|e| e.to_string())?;
    let body = form.query().unwrap_or_default().to_owned();

    let response = reqwest::Client::new()
        .post(url)
        .header("content-type", "application/x-www-form-urlencoded")
        .body(body)
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|e| e.to_string())?;
    let data: Value = response.json().await.map_err(|e| e.to_string())?;

    let result = parse(&data, romanize);
    if result.is_empty() {
        return Err("Empty translation response".into());
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_segments() {
        let data = serde_json::json!([[
            ["Bonjour ", "Hello "],
            ["ami", "friend"],
            [null, null, null, "konnichiwa"]
        ]]);
        assert_eq!(parse(&data, false), "Bonjour ami");
        assert_eq!(parse(&data, true), "konnichiwa");
    }

    #[test]
    fn rejects_bad_language_codes() {
        assert!(valid_language("ja"));
        assert!(!valid_language("en&q=1"));
    }
}
