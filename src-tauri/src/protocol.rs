use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_opener::OpenerExt;
use url::Url;

use crate::events::EVENT_NAVIGATE;

#[derive(Debug, Clone, Serialize)]
pub struct NavigatePayload {
    pub target: String,
    pub value: Option<String>,
}

/// Strictly parse and handle a `hayase://...` or `anesa://...` deep link.
///
/// Mirrors Electron behavior as closely as practical:
/// - raw form `hayase://<target>/<value...>` or `anesa://<target>/<value...>`
///   (value may include `?`/`#` for OAuth callbacks)
/// - `donate` opens the sponsors page externally; `devtools` is debug-only
/// - all valid parsed targets are forwarded to the renderer as navigate events
///
/// Security: reject credentials, cap length, normalize target, and never execute shell commands.
pub fn parse_deep_link(raw: &str) -> Option<NavigatePayload> {
    if raw.len() > 4096 {
        log::warn!("Ignoring oversized deep link");
        return None;
    }
    let parsed = match Url::parse(raw) {
        Ok(u) => u,
        Err(e) => {
            log::warn!("Failed to parse deep link: {e}");
            return None;
        }
    };

    if !matches!(parsed.scheme(), "hayase" | "anesa") {
        return None;
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        log::warn!("Ignoring deep link with credentials");
        return None;
    }

    let host = parsed.host_str().unwrap_or_default().to_ascii_lowercase();

    // Reconstruct the remainder (path + query + fragment) to preserve OAuth payloads
    // like `hayase://authorize/#access_token=...` or `hayase://authorize/?code=...`.
    let mut remainder = parsed.path().to_string();
    if let Some(q) = parsed.query() {
        remainder.push('?');
        remainder.push_str(q);
    }
    if let Some(f) = parsed.fragment() {
        remainder.push('#');
        remainder.push_str(f);
    }
    let remainder = remainder.trim_start_matches('/').to_string();

    let (target, value) = if !host.is_empty() {
        if remainder.is_empty() {
            (host, None)
        } else {
            (host, Some(remainder))
        }
    } else if remainder.is_empty() {
        return None;
    } else {
        // Fallback: hayase:///target/value
        let mut parts = remainder.splitn(2, '/');
        let target = parts.next().unwrap_or_default().to_string();
        let value = parts
            .next()
            .map(|s| s.to_string())
            .filter(|s| !s.is_empty());
        (target, value)
    };

    let target = target.to_ascii_lowercase();
    if target.is_empty() {
        return None;
    }

    Some(NavigatePayload { target, value })
}

pub fn handle_deep_link<R: Runtime>(app: &AppHandle<R>, raw: &str) {
    let Some(payload) = parse_deep_link(raw) else {
        return;
    };

    match payload.target.as_str() {
        "donate" => {
            let _ = app
                .opener()
                .open_url("https://github.com/sponsors/ThaUnknown/", None::<String>);
        }
        "devtools" => {
            if let Some(window) = app.get_webview_window("main") {
                window.open_devtools();
            }
        }
        _ => {}
    }

    // Electron forwards all parsed protocol navigations to the renderer.
    let _ = app.emit(EVENT_NAVIGATE, payload);
}

#[cfg(test)]
mod tests {
    use super::parse_deep_link;

    #[test]
    fn parses_hayase_and_anesa_schemes() {
        let legacy = parse_deep_link("hayase://anime/154587").unwrap();
        assert_eq!(legacy.target, "anime");
        assert_eq!(legacy.value.as_deref(), Some("154587"));

        let alias = parse_deep_link("anesa://authorize/#access_token=abc&state=1").unwrap();
        assert_eq!(alias.target, "authorize");
        assert_eq!(alias.value.as_deref(), Some("#access_token=abc&state=1"));
    }

    #[test]
    fn rejects_unknown_schemes_credentials_and_oversized_links() {
        assert!(parse_deep_link("https://hayase.watch/anime/1").is_none());
        assert!(parse_deep_link("anesa://user:pass@anime/1").is_none());
        let huge = format!("anesa://anime/{}", "a".repeat(4100));
        assert!(parse_deep_link(&huge).is_none());
    }
}
