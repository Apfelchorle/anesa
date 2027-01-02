//! Tauri command surface.
//!
//! Names and argument shapes are consumed by `src-tauri/init-bridge.js`, which
//! mirrors the `native` TypeScript contract used by `hayase-interface`.
//! Security-sensitive arguments are validated here before touching the engine.

use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager, Runtime, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

use crate::discord::{DiscordState, MediaPositionState, SessionMetadata};
use crate::events::{EVENT_ERROR, EVENT_TORRENT_SUBTITLE, EVENT_UPDATE_PROGRESS};
use crate::net::NetState;
use crate::player::PlayerState;
use crate::remote::{RemoteHostOptions, RemoteHostState};
use crate::security::{
    resolve_macos_app, validate_download_dir, validate_external_url, validate_infohash,
    validate_player_executable, validate_player_url, validate_remote_fetch_url,
    validate_torrent_identifier,
};
use crate::settings::{AppSettings, SettingsState};
use crate::torrent::{
    Attachment, Chapter, ClientSettings, FileInfo, LibraryEntry, PeerCountScrape, PeerInfo,
    ProtocolStatus, SubtitleTrack, TorrentBackend, TorrentFile, TorrentInfo, TorrentSecurityReport,
    TorrentSource, TorrentState, TrackerStats,
};

// --- App / window / shell ---

#[tauri::command]
pub fn toggle_discord_details(
    discord: State<'_, DiscordState>,
    enabled: bool,
) -> Result<(), String> {
    discord.set_allow_details(enabled);
    Ok(())
}

#[tauri::command]
pub fn set_media_session(
    discord: State<'_, DiscordState>,
    metadata: SessionMetadata,
    media_id: Option<i64>,
    duration: Option<f64>,
) -> Result<(), String> {
    discord.set_session(metadata, media_id, duration);
    Ok(())
}

#[tauri::command]
pub fn set_position_state(
    discord: State<'_, DiscordState>,
    state: MediaPositionState,
    paused: Option<String>,
) -> Result<(), String> {
    discord.set_position(state, paused);
    Ok(())
}

#[tauri::command]
pub fn set_play_back_state(discord: State<'_, DiscordState>, state: String) -> Result<(), String> {
    discord.set_playback(state);
    Ok(())
}

#[tauri::command]
pub fn version(app: AppHandle) -> String {
    app.package_info().version.to_string()
}

#[tauri::command]
pub fn open_url(app: AppHandle, url: String) -> Result<(), String> {
    let validated = validate_external_url(&url)?;
    app.opener()
        .open_url(validated.as_str(), None::<String>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
pub fn window_minimise(window: WebviewWindow) -> Result<(), String> {
    #[cfg(desktop)]
    {
        window.minimize().map_err(|e| e.to_string())
    }
    #[cfg(mobile)]
    {
        let _ = window;
        Ok(())
    }
}

#[tauri::command]
pub fn window_maximise(window: WebviewWindow) -> Result<(), String> {
    #[cfg(desktop)]
    {
        if window.is_maximized().map_err(|e| e.to_string())? {
            window.unmaximize().map_err(|e| e.to_string())
        } else {
            window.maximize().map_err(|e| e.to_string())
        }
    }
    #[cfg(mobile)]
    {
        let _ = window;
        Ok(())
    }
}

#[tauri::command]
pub fn window_fullscreen(window: WebviewWindow, enabled: bool) -> Result<(), String> {
    #[cfg(desktop)]
    {
        window.set_fullscreen(enabled).map_err(|e| e.to_string())
    }
    #[cfg(mobile)]
    {
        let _ = (window, enabled);
        Ok(())
    }
}

#[tauri::command]
pub fn window_close(
    window: WebviewWindow,
    settings: State<'_, SettingsState>,
) -> Result<(), String> {
    #[cfg(desktop)]
    {
        if settings.get().hide_to_tray {
            window.hide().map_err(|e| e.to_string())
        } else {
            window.close().map_err(|e| e.to_string())
        }
    }
    #[cfg(mobile)]
    {
        let _ = (window, settings);
        Ok(())
    }
}

#[tauri::command]
pub fn window_focus(window: WebviewWindow) -> Result<(), String> {
    #[cfg(desktop)]
    {
        if window.is_minimized().map_err(|e| e.to_string())? {
            window.unminimize().map_err(|e| e.to_string())?;
        }
        window.show().map_err(|e| e.to_string())?;
        window.set_focus().map_err(|e| e.to_string())
    }
    #[cfg(mobile)]
    {
        let _ = window;
        Ok(())
    }
}

#[tauri::command]
pub fn app_restart(app: AppHandle) {
    app.restart();
}

#[tauri::command]
pub fn app_quit(app: AppHandle, player: State<'_, PlayerState>) {
    player.kill();
    app.exit(0);
}

#[tauri::command]
pub fn set_zoom(
    window: WebviewWindow,
    scale: f64,
    settings: State<'_, SettingsState>,
) -> Result<AppSettings, String> {
    let clamped = if scale.is_finite() {
        scale.clamp(0.3, 2.5)
    } else {
        1.0
    };
    #[cfg(desktop)]
    window.set_zoom(clamped).map_err(|e| e.to_string())?;
    #[cfg(mobile)]
    let _ = window;
    Ok(settings.update(|s| s.zoom = clamped))
}

#[tauri::command]
pub fn set_hide_to_tray(settings: State<'_, SettingsState>, enabled: bool) -> AppSettings {
    settings.update(|s| s.hide_to_tray = enabled)
}

#[tauri::command]
pub async fn select_player<R: Runtime>(
    app: AppHandle<R>,
    settings: State<'_, SettingsState>,
) -> Result<Option<String>, String> {
    let Some(file) = app.dialog().file().blocking_pick_file() else {
        return Ok(settings.get().player_path);
    };
    let path = file.into_path().map_err(|e| e.to_string())?;
    let validated = validate_player_executable(path.to_string_lossy().as_ref())?;
    let path_str = validated.to_string_lossy().into_owned();
    settings.update(|s| s.player_path = Some(path_str.clone()));

    // Match Electron behavior: return a display-friendly basename on selection.
    let display = Path::new(&path_str)
        .file_stem()
        .and_then(|s| s.to_str())
        .map(|s| s.to_string())
        .unwrap_or(path_str);
    Ok(Some(display))
}

#[tauri::command]
pub async fn select_download<R: Runtime>(
    app: AppHandle<R>,
    settings: State<'_, SettingsState>,
    torrent: State<'_, TorrentState>,
    _kind: Option<String>,
) -> Result<Option<String>, String> {
    // Android and iOS have no folder picker here, so downloads stay where they are.
    #[cfg(mobile)]
    {
        let _ = (app, torrent);
        Ok(settings.get().torrent_path)
    }
    #[cfg(desktop)]
    {
        let Some(folder) = app.dialog().file().blocking_pick_folder() else {
            return Ok(settings.get().torrent_path);
        };
        let path = folder.into_path().map_err(|e| e.to_string())?;
        let validated = validate_download_dir(path.to_string_lossy().as_ref())?;
        let mut path_str = validated.to_string_lossy().into_owned();
        if !path_str.ends_with(std::path::MAIN_SEPARATOR) {
            path_str.push(std::path::MAIN_SEPARATOR);
        }
        settings.update(|s| s.torrent_path = Some(path_str.clone()));
        torrent.backend().set_download_dir(&path_str).await?;
        Ok(Some(path_str))
    }
}

/// Spawn an external player for a localhost streaming URL.
/// Hardened vs Electron: URL parsed/validated, executable validated, previous
/// player killed, no shell, and child-process cleanup on exit.
#[tauri::command]
pub async fn spawn_player(
    settings: State<'_, SettingsState>,
    player: State<'_, PlayerState>,
    url: String,
) -> Result<(), String> {
    let player_url = validate_player_url(&url)?;
    let stored = settings
        .get()
        .player_path
        .ok_or_else(|| "No player selected".to_string())?;
    let exe = validate_player_executable(&stored)?;
    let exe = resolve_macos_app(&exe);

    #[cfg(target_os = "linux")]
    if std::env::var_os("FLATPAK_ID").is_some() {
        use std::process::Command;
        let exe_str = exe.to_string_lossy().into_owned();
        player.kill();
        let status = Command::new("flatpak-spawn")
            .args(["--host", &exe_str, player_url.as_str()])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map_err(|e| e.to_string())?;
        if !status.success() {
            return Err("External player exited with an error".into());
        }
        return Ok(());
    }

    player.spawn(&exe, player_url.as_str())
}

#[tauri::command]
pub fn open_ui_devtools(window: WebviewWindow) {
    window.open_devtools();
}

#[tauri::command]
pub fn open_torrent_devtools(app: AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        window.open_devtools();
    }
}

// --- Settings ---

#[tauri::command]
pub fn get_settings(settings: State<'_, SettingsState>) -> AppSettings {
    settings.get()
}

#[tauri::command]
pub async fn update_settings(
    app: AppHandle,
    state: State<'_, SettingsState>,
    torrent: State<'_, TorrentState>,
    remote: State<'_, RemoteHostState>,
    settings: ClientSettings,
) -> Result<AppSettings, String> {
    if !settings.nzb_domain.is_empty() || !settings.nzb_login.is_empty() {
        warn_once!("NZB settings are stored but NZB support is not implemented");
    }
    let mode = settings.remote_access.clone();
    let updated = state.update(|s| s.torrent_settings = settings.clone());
    torrent.backend().update_settings(&settings).await?;

    let data_dir = app
        .path()
        .app_config_dir()
        .map_err(|e| e.to_string())?
        .join("remote");
    let options = RemoteHostOptions {
        remote_mapping: mode == "localAndRemote",
        ..Default::default()
    };
    remote
        .apply(torrent.backend(), data_dir, &mode, options)
        .await?;

    Ok(updated)
}

#[tauri::command]
pub fn set_doh(
    settings: State<'_, SettingsState>,
    net: State<'_, NetState>,
    dns: String,
) -> Result<AppSettings, String> {
    let dns = dns.trim();
    let doh = if dns.is_empty() { None } else { Some(dns) };
    net.set_doh(doh)?;
    Ok(settings.update(|s| s.doh = doh.map(str::to_string)))
}

#[tauri::command]
pub fn set_torrent_security_scan(settings: State<'_, SettingsState>, enabled: bool) -> AppSettings {
    settings.update(|s| s.torrent_security_scan = enabled)
}

#[tauri::command]
pub fn enable_cors(net: State<'_, NetState>, urls: Vec<String>) -> Result<Vec<String>, String> {
    let added = net.cors().add_urls(&urls)?;
    if !added.is_empty() {
        log::info!("Enabled CORS proxy hosts: {}", added.join(", "));
    }
    Ok(added)
}

#[tauri::command]
pub fn set_angle(settings: State<'_, SettingsState>, angle: String) -> AppSettings {
    // The ANGLE backend is selected by WebView2/WebKitGTK at process startup and
    // cannot be changed through Tauri. Persist the value for contract parity, but
    // do not restart the app for a setting that has no effect.
    if angle != "default" {
        warn_once!(
            "ANGLE backend selection is not implemented; storing {angle} without applying it"
        );
    }
    settings.update(|s| s.angle = Some(angle))
}

// --- Device / logs / misc ---

#[tauri::command]
pub async fn get_logs(app: AppHandle) -> Result<String, String> {
    let log_dir = app.path().app_log_dir().map_err(|e| e.to_string())?;
    let candidates = ["hayase.log", "Hayase.log"];
    for name in candidates {
        let path = log_dir.join(name);
        if path.exists() {
            return tail_file(&path, 512 * 1024);
        }
    }
    Ok(String::new())
}

fn tail_file(path: &std::path::Path, max_bytes: u64) -> Result<String, String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let len = file.metadata().map_err(|e| e.to_string())?.len();
    let start = len.saturating_sub(max_bytes);
    file.seek(SeekFrom::Start(start))
        .map_err(|e| e.to_string())?;
    let mut buf = String::new();
    file.read_to_string(&mut buf).map_err(|e| e.to_string())?;
    Ok(buf)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeviceInfo {
    pub features: Value,
    pub info: Value,
    pub cpu: CpuInfo,
    pub ram: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuInfo {
    pub model: String,
    pub speed: u64,
}

#[tauri::command]
pub async fn get_device_info() -> Result<DeviceInfo, String> {
    let mut sys = sysinfo::System::new().map_err(|e| e.to_string())?;
    sys.refresh_cpu_all();
    sys.refresh_memory();
    let cpu = sys.cpus().first();
    Ok(DeviceInfo {
        // GPU feature status/info is not available cross-platform without extra
        // platform-specific code; preserve the shape for the UI.
        features: serde_json::json!({}),
        info: Value::Null,
        cpu: CpuInfo {
            model: cpu.map(|c| c.brand().to_string()).unwrap_or_default(),
            speed: cpu.map(|c| c.frequency()).unwrap_or(0),
        },
        ram: sys.total_memory(),
    })
}

#[tauri::command]
pub fn default_transparency() -> bool {
    false
}

#[cfg(any(target_os = "windows", test))]
fn argb_u32_to_hex(color: u32) -> String {
    let r = (color >> 16) & 0xff;
    let g = (color >> 8) & 0xff;
    let b = color & 0xff;
    format!("#{r:02x}{g:02x}{b:02x}")
}

#[cfg(any(target_os = "macos", test))]
fn macos_accent_code_to_hex(raw: &str) -> Option<String> {
    let code: i32 = raw.trim().parse().ok()?;
    let hex = match code {
        -1 => "#8c8c8c",
        0 => "#ff5257",
        1 => "#f7821b",
        2 => "#ffc600",
        3 => "#62ba46",
        4 => "#007aff",
        5 => "#a550a7",
        6 => "#f74f9e",
        _ => "#007aff",
    };
    Some(hex.to_string())
}

#[cfg(any(target_os = "linux", test))]
fn rgb_floats_to_hex(r: f64, g: f64, b: f64) -> Option<String> {
    if ![r, g, b]
        .into_iter()
        .all(|v| v.is_finite() && (0.0..=1.0).contains(&v))
    {
        return None;
    }
    let to_u8 = |v: f64| (v * 255.0).round().clamp(0.0, 255.0) as u8;
    Some(format!("#{:02x}{:02x}{:02x}", to_u8(r), to_u8(g), to_u8(b)))
}

#[cfg(target_os = "linux")]
fn parse_portal_accent_value(val: zbus::OwnedVariant) -> Option<String> {
    let (r, g, b): (f64, f64, f64) = val.try_into().ok()?;
    rgb_floats_to_hex(r, g, b)
}

#[cfg(target_os = "windows")]
async fn platform_accent_color() -> Option<String> {
    let hkcu = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER);
    let dwm = hkcu.open_subkey("Software\\Microsoft\\Windows\\DWM").ok()?;
    let color: u32 = dwm.get_value("ColorizationColor").ok()?;
    Some(argb_u32_to_hex(color))
}

#[cfg(target_os = "macos")]
async fn platform_accent_color() -> Option<String> {
    let output = tokio::process::Command::new("defaults")
        .args(["read", "-g", "AppleAccentColor"])
        .output()
        .await
        .ok()?;
    if !output.status.success() {
        return Some("#007aff".to_string());
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    macos_accent_code_to_hex(&stdout)
}

#[cfg(target_os = "linux")]
async fn platform_accent_color() -> Option<String> {
    let query = async {
        let conn = zbus::Connection::session().await.ok()?;
        let reply = conn
            .call_method(
                Some("org.freedesktop.portal.Desktop"),
                "/org/freedesktop/portal/desktop",
                Some("org.freedesktop.portal.Settings"),
                "ReadOne",
                &("org.freedesktop.appearance", "accent-color"),
            )
            .await
            .ok()?;
        let val: zbus::OwnedVariant = reply.body().deserialize().ok()?;
        parse_portal_accent_value(val)
    };
    tokio::time::timeout(std::time::Duration::from_millis(500), query)
        .await
        .ok()
        .flatten()
}

#[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
async fn platform_accent_color() -> Option<String> {
    None
}

#[tauri::command]
pub async fn accent_color() -> String {
    platform_accent_color()
        .await
        .unwrap_or_else(|| "#ffffff".to_string())
}

// --- Update checks (tied to Apfelchorle/anesa GitHub releases) ---

static LATEST_RELEASE_URL: std::sync::Mutex<Option<String>> = std::sync::Mutex::new(None);

fn version_newer(remote: &str, current: &str) -> bool {
    let parse = |s: &str| -> Vec<u64> {
        s.trim_start_matches('v')
            .split('.')
            .filter_map(|p| {
                p.chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect::<String>()
                    .parse()
                    .ok()
            })
            .collect()
    };
    let r = parse(remote);
    let c = parse(current);
    for i in 0..r.len().max(c.len()) {
        let rv = r.get(i).copied().unwrap_or(0);
        let cv = c.get(i).copied().unwrap_or(0);
        if rv != cv {
            return rv > cv;
        }
    }
    false
}

#[tauri::command]
pub async fn check_update(app: AppHandle, net: State<'_, NetState>) -> Result<bool, String> {
    let current = app.package_info().version.to_string();
    let client = net.clients().updater.clone();
    let resp = match client
        .get("https://api.github.com/repos/Apfelchorle/anesa/releases/latest")
        .send()
        .await
    {
        Ok(r) => r,
        Err(e) => {
            log::warn!("update check failed: {e}");
            return Ok(false);
        }
    };
    if !resp.status().is_success() {
        return Ok(false);
    }
    let json: serde_json::Value = match resp.json().await {
        Ok(v) => v,
        Err(e) => {
            log::warn!("update check parse failed: {e}");
            return Ok(false);
        }
    };
    let tag = json.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
    let url = json
        .get("html_url")
        .and_then(|v| v.as_str())
        .map(|s| s.to_string());
    let newer = version_newer(tag, &current);
    if newer {
        if let Some(u) = url {
            *LATEST_RELEASE_URL.lock().unwrap() = Some(u);
        }
    }
    let _ = app.emit(
        EVENT_UPDATE_PROGRESS,
        if newer { 0.0_f64 } else { 100.0_f64 },
    );
    Ok(newer)
}

#[tauri::command]
pub async fn update_ready(app: AppHandle) -> Result<(), String> {
    let _ = app.emit(EVENT_UPDATE_PROGRESS, 100.0_f64);
    Ok(())
}

#[tauri::command]
pub fn update_and_restart(app: AppHandle) {
    let url = LATEST_RELEASE_URL
        .lock()
        .unwrap()
        .clone()
        .unwrap_or_else(|| "https://github.com/Apfelchorle/anesa/releases/latest".to_string());
    let _ = app.opener().open_url(url, None::<String>);
}

#[allow(dead_code)]
pub fn emit_error<R: Runtime>(app: &AppHandle<R>, source: &str, message: &str) {
    let _ = app.emit(
        EVENT_ERROR,
        serde_json::json!({ "source": source, "message": message }),
    );
}

// --- Torrent backend ---

#[tauri::command]
pub async fn add_torrent(
    torrent: State<'_, TorrentState>,
    id: Value,
    media_id: i64,
    episode: i64,
    background: bool,
    folder_name: Option<String>,
) -> Result<Vec<TorrentFile>, String> {
    let source = TorrentSource::from_json(&id)?;
    if let TorrentSource::Url(url) = &source {
        if url.starts_with("magnet:?") {
            validate_torrent_identifier(url)?;
        } else if url.starts_with("http://") || url.starts_with("https://") {
            validate_remote_fetch_url(url)?;
        } else {
            validate_torrent_identifier(url)?;
        }
    }
    torrent
        .backend()
        .add_torrent(source, media_id, episode, background, folder_name)
        .await
}

#[tauri::command]
pub async fn torrent_active(torrent: State<'_, TorrentState>) -> Result<Vec<TorrentInfo>, String> {
    torrent.backend().active_torrents().await
}

#[tauri::command]
pub async fn torrent_info(
    torrent: State<'_, TorrentState>,
    hash: String,
) -> Result<TorrentInfo, String> {
    validate_infohash(&hash)?;
    torrent.backend().torrent_info(&hash).await
}

#[tauri::command]
pub async fn torrent_file_info(
    torrent: State<'_, TorrentState>,
    hash: String,
) -> Result<Vec<FileInfo>, String> {
    validate_infohash(&hash)?;
    torrent.backend().file_info(&hash).await
}

#[tauri::command]
pub async fn torrent_peer_info(
    torrent: State<'_, TorrentState>,
    hash: String,
) -> Result<Vec<PeerInfo>, String> {
    validate_infohash(&hash)?;
    torrent.backend().peer_info(&hash).await
}

#[tauri::command]
pub async fn torrent_trackers(
    torrent: State<'_, TorrentState>,
    hash: String,
) -> Result<std::collections::BTreeMap<String, TrackerStats>, String> {
    validate_infohash(&hash)?;
    torrent.backend().trackers(&hash).await
}

#[tauri::command]
pub async fn torrent_protocol_status(
    torrent: State<'_, TorrentState>,
    hash: String,
) -> Result<ProtocolStatus, String> {
    validate_infohash(&hash)?;
    torrent.backend().protocol_status(&hash).await
}

#[tauri::command]
pub async fn torrent_security_report(
    settings: State<'_, SettingsState>,
    torrent: State<'_, TorrentState>,
    remote: State<'_, RemoteHostState>,
) -> Result<TorrentSecurityReport, String> {
    if !settings.get().torrent_security_scan {
        return Err("Torrent security scan is disabled".into());
    }
    let mode = remote.mode().await;
    let running = remote.is_running().await;
    torrent.backend().security_report(&mode, running).await
}

#[tauri::command]
pub async fn torrent_library(
    torrent: State<'_, TorrentState>,
) -> Result<Vec<LibraryEntry>, String> {
    torrent.backend().library().await
}

#[tauri::command]
pub async fn torrent_cached(torrent: State<'_, TorrentState>) -> Result<Vec<String>, String> {
    torrent.backend().cached_torrents().await
}

#[tauri::command]
pub async fn torrent_rescan(
    torrent: State<'_, TorrentState>,
    hashes: Vec<String>,
) -> Result<(), String> {
    for hash in &hashes {
        validate_infohash(hash)?;
    }
    torrent.backend().rescan_torrents(&hashes).await
}

#[tauri::command]
pub async fn torrent_delete(
    torrent: State<'_, TorrentState>,
    hashes: Vec<String>,
) -> Result<(), String> {
    for hash in &hashes {
        validate_infohash(hash)?;
    }
    torrent.backend().delete_torrents(&hashes).await
}

#[tauri::command]
pub async fn torrent_remove_background(
    torrent: State<'_, TorrentState>,
    hashes: Vec<String>,
) -> Result<(), String> {
    for hash in &hashes {
        validate_infohash(hash)?;
    }
    torrent.backend().remove_background_torrents(&hashes).await
}

#[tauri::command]
pub async fn torrent_check_available_space(
    torrent: State<'_, TorrentState>,
    path: Option<String>,
) -> Result<u64, String> {
    if let Some(ref p) = path {
        validate_download_dir(p)?;
    }
    torrent
        .backend()
        .check_available_space(path.as_deref())
        .await
}

#[tauri::command]
pub async fn torrent_check_incoming_connections(
    torrent: State<'_, TorrentState>,
    port: u16,
) -> Result<bool, String> {
    torrent.backend().check_incoming_connections(port).await
}

#[tauri::command]
pub async fn torrent_create_nzb(
    torrent: State<'_, TorrentState>,
    hash: String,
    url: String,
) -> Result<(), String> {
    validate_infohash(&hash)?;
    validate_remote_fetch_url(&url)?;
    torrent.backend().create_nzb(&hash, &url).await
}

#[tauri::command]
pub async fn torrent_create_http_webseed(
    torrent: State<'_, TorrentState>,
    hash: String,
    url: String,
    authorization: Option<String>,
    file_index: Option<usize>,
    rate_limit: Option<u64>,
) -> Result<(), String> {
    validate_infohash(&hash)?;
    validate_remote_fetch_url(&url)?;
    torrent
        .backend()
        .create_http_webseed(
            &hash,
            &url,
            authorization.as_deref(),
            file_index,
            rate_limit,
        )
        .await
}

// --- Media pipeline (EBML extraction not fully ported yet) ---

#[tauri::command]
pub async fn torrent_attachments(
    torrent: State<'_, TorrentState>,
    hash: String,
    id: usize,
) -> Result<Vec<Attachment>, String> {
    validate_infohash(&hash)?;
    torrent.backend().attachments(&hash, id).await
}

#[tauri::command]
pub async fn torrent_tracks(
    torrent: State<'_, TorrentState>,
    hash: String,
    id: usize,
) -> Result<Vec<SubtitleTrack>, String> {
    validate_infohash(&hash)?;
    torrent.backend().tracks(&hash, id).await
}

#[tauri::command]
pub async fn torrent_chapters(
    torrent: State<'_, TorrentState>,
    hash: String,
    id: usize,
) -> Result<Vec<Chapter>, String> {
    validate_infohash(&hash)?;
    torrent.backend().chapters(&hash, id).await
}

#[derive(Debug, Clone, Serialize)]
struct SubtitleEventPayload {
    hash: String,
    id: usize,
    subtitle: SubtitleEvent,
    #[serde(rename = "trackNumber")]
    track_number: i64,
}

#[derive(Debug, Clone, Serialize)]
struct SubtitleEvent {
    text: String,
    time: f64,
    duration: f64,
}

/// Stream embedded subtitles as `torrent://subtitle` events.
///
/// Best-effort MKV subtitle cue extraction: parses subtitle blocks from the
/// on-disk media file (when available) and emits cues to the frontend, which
/// feeds them into Jassub. This enables embedded tracks (e.g. ASS/SRT-in-MKV)
/// that VLC can display but the web player otherwise can't access.
#[tauri::command]
pub async fn torrent_subtitles<R: Runtime>(
    app: AppHandle<R>,
    torrent: State<'_, TorrentState>,
    hash: String,
    id: usize,
) -> Result<(), String> {
    validate_infohash(&hash)?;

    let backend = torrent.backend();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = stream_embedded_subtitles(app, backend, hash, id).await {
            log::debug!("torrent_subtitles: {e}");
        }
    });
    Ok(())
}

async fn stream_embedded_subtitles<R: Runtime>(
    app: AppHandle<R>,
    backend: Arc<dyn TorrentBackend>,
    hash: String,
    id: usize,
) -> Result<(), String> {
    use crate::torrent::SubtitleSubscription;
    use tokio::sync::broadcast;

    let subscription: SubtitleSubscription = backend.subtitle_stream(&hash, id).await?;
    let SubtitleSubscription { cues, mut receiver } = subscription;

    for cue in cues {
        if emit_subtitle_cue(&app, &hash, id, cue).is_err() {
            return Ok(());
        }
    }

    loop {
        match receiver.recv().await {
            Ok(cue) => {
                if emit_subtitle_cue(&app, &hash, id, cue).is_err() {
                    return Ok(());
                }
            }
            Err(broadcast::error::RecvError::Lagged(_)) => continue,
            Err(broadcast::error::RecvError::Closed) => break,
        }
    }
    Ok(())
}

fn emit_subtitle_cue<R: Runtime>(
    app: &AppHandle<R>,
    hash: &str,
    id: usize,
    cue: crate::torrent::SubtitleCue,
) -> Result<(), String> {
    let payload = SubtitleEventPayload {
        hash: hash.to_string(),
        id,
        subtitle: SubtitleEvent {
            text: cue.text,
            time: cue.time,
            duration: cue.duration,
        },
        track_number: cue.track_number,
    };
    app.emit(EVENT_TORRENT_SUBTITLE, payload)
        .map_err(|e| format!("emit failed: {e}"))
}

#[tauri::command]
pub async fn cast_discover(
    app: AppHandle,
    cast: State<'_, crate::cast::Discovery>,
) -> Result<Vec<crate::cast::CastDevice>, String> {
    let discovery = cast.inner().clone();
    let handle = app.clone();
    discovery.start(move |devices| {
        if let Err(error) = handle.emit(crate::events::EVENT_DISPLAYS, devices) {
            log::debug!("Failed to emit displays: {error}");
        }
    });
    Ok(discovery.devices())
}

#[tauri::command]
pub async fn cast_play(
    host: String,
    hash: String,
    id: usize,
    media: Value,
    torrent: State<'_, TorrentState>,
    sessions: State<'_, crate::cast::Sessions>,
) -> Result<(), String> {
    validate_infohash(&hash)?;
    let backend = torrent.backend();
    sessions.play(&host, backend, &hash, id, media).await
}

#[tauri::command]
pub async fn cast_close(
    host: String,
    sessions: State<'_, crate::cast::Sessions>,
) -> Result<(), String> {
    sessions.close(&host).await
}

#[tauri::command]
pub async fn torrent_update_peer_counts(
    torrent: State<'_, TorrentState>,
    hashes: Vec<String>,
) -> Result<Vec<PeerCountScrape>, String> {
    for hash in &hashes {
        validate_infohash(hash)?;
    }
    torrent.backend().update_peer_counts(&hashes).await
}

#[tauri::command]
pub fn torrent_download_progress(window: WebviewWindow, percent: f64) {
    #[cfg(desktop)]
    {
        use tauri::window::{ProgressBarState, ProgressBarStatus};
        let p = if percent.is_finite() {
            percent.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let state = if p <= 0.0 || p >= 1.0 {
            ProgressBarState {
                status: Some(ProgressBarStatus::None),
                progress: None,
            }
        } else {
            ProgressBarState {
                status: Some(ProgressBarStatus::Normal),
                progress: Some((p * 100.0).round() as u64),
            }
        };
        let _ = window.set_progress_bar(state);
    }
    #[cfg(mobile)]
    let _ = (window, percent);
}

#[tauri::command]
pub fn debug(levels: String) {
    if !levels.is_empty() {
        warn_once!("debug command is not implemented; ignoring levels={levels}");
    }
}

#[tauri::command]
pub fn profile(seconds: u64) {
    warn_once!("profile command is not implemented; ignoring seconds={seconds}");
}

#[cfg(test)]
mod tests {
    use super::{argb_u32_to_hex, macos_accent_code_to_hex, rgb_floats_to_hex};

    #[test]
    fn formats_windows_argb_colorization() {
        assert_eq!(argb_u32_to_hex(0xc400_78d7), "#0078d7");
        assert_eq!(argb_u32_to_hex(0xff1a_2b3c), "#1a2b3c");
    }

    #[test]
    fn maps_macos_accent_codes() {
        assert_eq!(macos_accent_code_to_hex("-1\n").as_deref(), Some("#8c8c8c"));
        assert_eq!(macos_accent_code_to_hex("5").as_deref(), Some("#a550a7"));
        assert!(macos_accent_code_to_hex("not-a-number").is_none());
    }

    #[test]
    fn formats_and_validates_portal_rgb_floats() {
        assert_eq!(rgb_floats_to_hex(0.0, 0.5, 1.0).as_deref(), Some("#0080ff"));
        assert!(rgb_floats_to_hex(-0.1, 0.5, 0.5).is_none());
        assert!(rgb_floats_to_hex(f64::NAN, 0.5, 0.5).is_none());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn parses_portal_variant_tuple() {
        let val = zbus::OwnedVariant::try_from(zbus::Structure::from((0.2_f64, 0.4_f64, 0.8_f64)))
            .unwrap();
        assert_eq!(
            super::parse_portal_accent_value(val).as_deref(),
            Some("#3366cc")
        );
    }
}
