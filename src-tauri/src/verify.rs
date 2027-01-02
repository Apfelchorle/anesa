#[cfg(desktop)]
use std::collections::HashSet;
#[cfg(desktop)]
use std::sync::mpsc;
#[cfg(desktop)]
use std::time::Duration;

use tauri::AppHandle;
#[cfg(desktop)]
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
#[cfg(desktop)]
use url::Url;

#[tauri::command]
pub async fn open_anilist_verification(app: AppHandle) -> Result<String, String> {
    // A second window is not available on Android or iOS.
    #[cfg(mobile)]
    {
        let _ = app;
        Err("AniList verification is not available on this device yet".to_string())
    }
    #[cfg(desktop)]
    verify_in_window(app).await
}

#[cfg(desktop)]
async fn verify_in_window(app: AppHandle) -> Result<String, String> {
    // Reuse an existing verification window if one is open.
    if let Some(existing) = app.get_webview_window("anilist-verify") {
        let _ = existing.set_focus();
        return Ok("already-open".to_string());
    }

    // Capture the WebView2 user agent from the main window. Use a std channel
    // so we do not depend on tokio's time feature.
    let (ua_tx, ua_rx) = mpsc::channel();
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.eval_with_callback("navigator.userAgent", move |res| {
            let _ = ua_tx.send(res);
        });
    }

    let verify_url = "https://s4.anilist.co/file/anilistcdn/user/avatar/large/default.png";
    let window = WebviewWindowBuilder::new(
        &app,
        "anilist-verify",
        WebviewUrl::External(
            verify_url
                .parse()
                .map_err(|e: url::ParseError| e.to_string())?,
        ),
    )
    .title("Verify AniList images")
    .inner_size(900.0, 700.0)
    .build()
    .map_err(|e| e.to_string())?;

    let (close_tx, close_rx) = tokio::sync::oneshot::channel();
    let close_tx = std::sync::Arc::new(std::sync::Mutex::new(Some(close_tx)));
    window.on_window_event(move |event| {
        if let tauri::WindowEvent::Destroyed = event {
            if let Some(tx) = close_tx.lock().ok().and_then(|mut guard| guard.take()) {
                let _ = tx.send(());
            }
        }
    });

    // Wait briefly for the user agent result.
    let ua = ua_rx
        .recv_timeout(Duration::from_secs(5))
        .unwrap_or_default();
    let ua = ua.trim().trim_matches('"').to_string();

    // Wait for the user to close the window.
    let _ = close_rx.await;

    // Read cookies on a separate thread to avoid the Windows deadlock noted in
    // the Tauri docs for `cookies_for_url`.
    let main = app
        .get_webview_window("main")
        .ok_or("main window not found")?;
    let (cookie_tx, cookie_rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut parts: Vec<String> = Vec::new();
        let mut seen = HashSet::new();
        for url_str in ["https://s4.anilist.co/", "https://anilist.co/"] {
            if let Ok(url) = url_str.parse::<Url>() {
                if let Ok(cookies) = main.cookies_for_url(url) {
                    for c in cookies {
                        let name = c.name().to_string();
                        if seen.insert(name.clone()) {
                            parts.push(format!("{}={}", name, c.value()));
                        }
                    }
                }
            }
        }
        let _ = cookie_tx.send(parts.join("; "));
    });
    let cookie = cookie_rx.recv().unwrap_or_default();

    if !cookie.contains("cf_clearance") {
        return Err(
            "Verification did not complete: no Cloudflare clearance cookie was captured. \
             Please solve the challenge in the window and try again."
                .to_string(),
        );
    }

    crate::proxy::set_anilist_session(Some(crate::proxy::AniListSession {
        cookie,
        user_agent: ua,
    }));

    Ok("verified".to_string())
}
