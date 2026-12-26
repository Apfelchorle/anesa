//! Discord Rich Presence.
//!
//! The IPC client is synchronous, so it lives on a dedicated thread and the
//! Tauri commands only enqueue state updates. Updates are coalesced on a 2 s
//! timer (matching Electron) and the client reconnects with backoff when Discord
//! is not running.

use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use discord_rich_presence::activity::{
    Activity, ActivityType, Assets, Button, StatusDisplayType, Timestamps,
};
use discord_rich_presence::{DiscordIpc, DiscordIpcClient};
use serde::Deserialize;

const CLIENT_ID: &str = "954855428355915797";
const UPDATE_INTERVAL: Duration = Duration::from_secs(2);
const RECONNECT_INTERVAL: Duration = Duration::from_secs(5);

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionMetadata {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub image: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaPositionState {
    #[serde(default)]
    pub duration: f64,
    #[serde(default)]
    pub position: f64,
}

enum Message {
    AllowDetails(bool),
    Session {
        metadata: SessionMetadata,
        media_id: Option<i64>,
        duration: Option<f64>,
    },
    Position {
        state: MediaPositionState,
        paused: Option<String>,
    },
    Playback(String),
}

pub struct DiscordState {
    tx: Sender<Message>,
}

impl DiscordState {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let _ = thread::Builder::new()
            .name("discord-rpc".into())
            .spawn(move || run(rx));
        Self { tx }
    }

    pub fn set_allow_details(&self, enabled: bool) {
        let _ = self.tx.send(Message::AllowDetails(enabled));
    }

    pub fn set_session(
        &self,
        metadata: SessionMetadata,
        media_id: Option<i64>,
        duration: Option<f64>,
    ) {
        let _ = self.tx.send(Message::Session {
            metadata,
            media_id,
            duration,
        });
    }

    pub fn set_position(&self, state: MediaPositionState, paused: Option<String>) {
        let _ = self.tx.send(Message::Position { state, paused });
    }

    pub fn set_playback(&self, state: String) {
        let _ = self.tx.send(Message::Playback(state));
    }
}

fn run(rx: mpsc::Receiver<Message>) {
    let mut client: Option<DiscordIpcClient> = None;
    let mut allow_details = true;
    let mut session: Option<SessionMetadata> = None;
    let mut media_id: Option<i64> = None;
    let mut duration = 0.0f64;
    let mut position: Option<f64> = None;
    let mut playback = "none".to_string();
    let mut dirty = true;
    let mut last_update = Instant::now() - UPDATE_INTERVAL;
    let mut next_connect = Instant::now();

    loop {
        match rx.recv_timeout(Duration::from_millis(200)) {
            Ok(message) => {
                match message {
                    Message::AllowDetails(enabled) => allow_details = enabled,
                    Message::Session {
                        metadata,
                        media_id: id,
                        duration: len,
                    } => {
                        let same_session = session
                            .as_ref()
                            .is_some_and(|prev| prev.title == metadata.title)
                            && media_id == id;
                        if metadata.title.is_empty() {
                            session = None;
                        } else {
                            session = Some(metadata);
                        }
                        media_id = id;
                        if let Some(len) = len {
                            if len.is_finite() && len > 0.0 {
                                duration = len;
                            }
                        }
                        if !same_session || session.is_none() {
                            position = None;
                        }
                    }
                    Message::Position { state, paused } => {
                        if state.duration.is_finite() && state.duration > 0.0 {
                            duration = state.duration;
                        }
                        if state.position.is_finite() {
                            position = Some(state.position.max(0.0));
                        }
                        if let Some(paused) = paused {
                            playback = paused;
                        }
                    }
                    Message::Playback(state) => playback = state,
                }
                dirty = true;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }

        let now = Instant::now();
        if client.is_none() && session.is_some() && now >= next_connect {
            let mut candidate = DiscordIpcClient::new(CLIENT_ID);
            match candidate.connect() {
                Ok(()) => {
                    log::debug!("Connected to Discord IPC");
                    client = Some(candidate);
                    dirty = true;
                }
                Err(error) => {
                    log::debug!("Discord IPC unavailable: {error}");
                    next_connect = now + RECONNECT_INTERVAL;
                }
            }
        }

        if dirty && last_update.elapsed() >= UPDATE_INTERVAL {
            if let Some(ipc) = client.as_mut() {
                let result = match session.as_ref() {
                    Some(metadata) => {
                        let activity = build_activity(
                            metadata,
                            media_id,
                            duration,
                            position,
                            &playback,
                            allow_details,
                        );
                        ipc.set_activity(activity)
                    }
                    None => ipc.clear_activity(),
                };
                if let Err(error) = result {
                    log::debug!("Discord IPC update failed: {error}");
                    client = None;
                    next_connect = Instant::now() + RECONNECT_INTERVAL;
                }
            }
            dirty = false;
            last_update = Instant::now();
        }
    }
}

fn build_activity<'a>(
    session: &'a SessionMetadata,
    media_id: Option<i64>,
    duration: f64,
    position: Option<f64>,
    playback: &str,
    allow_details: bool,
) -> Activity<'a> {
    let details_enabled = allow_details;
    let title = if details_enabled {
        session.title.as_str()
    } else {
        "Anime"
    };
    let state = if details_enabled {
        session
            .description
            .as_deref()
            .filter(|desc| !desc.is_empty())
            .unwrap_or("Streaming anime torrents! 🍿")
    } else {
        "Streaming anime torrents! 🍿"
    };
    let image = if details_enabled {
        session
            .image
            .as_deref()
            .filter(|img| !img.is_empty())
            .unwrap_or("logo")
    } else {
        "logo"
    };
    let media_url = match media_id {
        Some(id) if details_enabled => format!("https://anilist.co/anime/{id}"),
        _ => "https://anilist.co/user/unbreaking/".to_string(),
    };

    let mut activity = Activity::new()
        .activity_type(ActivityType::Watching)
        .status_display_type(StatusDisplayType::Details)
        .details(title)
        .details_url(media_url)
        .state(state)
        .assets(
            Assets::new()
                .large_image(image)
                .large_text(title)
                .small_image("logo")
                .small_text("Watching on anesa"),
        );

    if details_enabled {
        if let Some(position) = position {
            let now = now_ms();
            let start = now - (position * 1000.0).round() as i64;
            let mut timestamps = Timestamps::new().start(start);
            if playback == "playing" && duration > 0.0 {
                timestamps = timestamps.end(start + (duration * 1000.0).round() as i64);
            }
            activity = activity.timestamps(timestamps);
        }
    }

    if details_enabled {
        if let Some(id) = media_id {
            activity = activity.buttons(vec![
                Button::new(
                    "Download app",
                    "https://anesa.apfelchorle.workers.dev/#download",
                ),
                Button::new("Watch on anesa", format!("anesa://anime/{id}")),
            ]);
        }
    }

    activity
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_activity_respects_privacy_toggle() {
        let session = SessionMetadata {
            title: "Frieren".into(),
            description: Some("Episode 1".into()),
            image: Some("https://example.com/cover.jpg".into()),
        };

        let public_json = serde_json::to_value(build_activity(
            &session,
            Some(154587),
            1440.0,
            Some(120.0),
            "playing",
            true,
        ))
        .unwrap();
        assert_eq!(public_json["details"], "Frieren");
        assert_eq!(public_json["state"], "Episode 1");
        assert_eq!(
            public_json["details_url"],
            "https://anilist.co/anime/154587"
        );
        assert!(public_json["timestamps"]["start"].is_i64());
        assert!(public_json["timestamps"]["end"].is_i64());
        assert_eq!(public_json["buttons"].as_array().unwrap().len(), 2);

        let private_json = serde_json::to_value(build_activity(
            &session,
            Some(154587),
            1440.0,
            Some(120.0),
            "playing",
            false,
        ))
        .unwrap();
        assert_eq!(private_json["details"], "Anime");
        assert_eq!(private_json["state"], "Streaming anime torrents! 🍿");
        assert_eq!(
            private_json["details_url"],
            "https://anilist.co/user/unbreaking/"
        );
        assert!(private_json.get("timestamps").is_none());
        assert!(private_json.get("buttons").is_none());
    }

    #[test]
    fn build_activity_omits_end_timestamp_when_paused() {
        let session = SessionMetadata {
            title: "Frieren".into(),
            description: None,
            image: None,
        };
        let json = serde_json::to_value(build_activity(
            &session,
            None,
            1440.0,
            Some(60.0),
            "paused",
            true,
        ))
        .unwrap();
        assert_eq!(json["details_url"], "https://anilist.co/user/unbreaking/");
        assert!(json["timestamps"]["start"].is_i64());
        assert!(json["timestamps"].get("end").is_none());
        assert!(json.get("buttons").is_none());
    }
}
