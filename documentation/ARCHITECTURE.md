# Architecture

## Overview

Anesa is a Tauri 2 desktop app. The **Rust backend** (`src-tauri/`) owns the torrent engine, streaming server, and media parsing. The **SvelteKit frontend** (`interface/`) renders the UI and talks to the backend over Tauri IPC + a loopback HTTP stream server.

```
┌────────────────────────────┐         Tauri IPC          ┌────────────────────────────┐
│  Frontend (SvelteKit)      │  ── invoke('torrent_*') ──►│  Rust backend (Tauri 2)    │
│  interface/src             │  ◄── emit('torrent://…') ──│  src-tauri/src             │
│                            │                            │                            │
│  native.* (bridge)         │  HTTP Range (127.0.0.1)    │  librqbit Session          │
│  player <video src=url>    │  ────────────────────────► │  stream_server (axum)      │
└────────────────────────────┘                            └────────────────────────────┘
```

## Backend modules (`src-tauri/src`)

| Module | Responsibility |
|--------|----------------|
| `commands.rs` | Tauri command surface; validates args; emits events. Unsupported commands `warn_once!` and reject/log (see `macros.rs`). |
| `discord.rs` | Discord Rich Presence IPC worker (2 s coalescing, reconnect/backoff). |
| `lib.rs` | App setup, plugin registration, window, deep-link. |
| `events.rs` | Event name constants (`torrent://subtitle`, etc.). |
| `macros.rs` | `warn_once!` logging macro for intentionally unsupported commands. |
| `player.rs` | Player state. |
| `protocol.rs` | Deep-link protocol (`hayase://` + `anesa://` alias; `hayase://` kept for OAuth redirects). |
| `security.rs` | Path/URL/hash validation + host allowlist. |
| `settings.rs` | App settings persistence. |
| `cast/` | `chromecast.rs`, `castv2.rs`, `session.rs`: mDNS discovery, CASTV2 transport, receiver launch/load/close, device sessions. |
| `remote/` | `crypto.rs`, `channel.rs`, `dispatch.rs`, `auth.rs`, `tls.rs`, `server.rs`, `mdns.rs`, `advertise.rs`, `api.rs`, `host.rs`, `ratelimit.rs`: remote-access host protocol, TLS/CA, discovery, torrent API. |
| `torrent/mod.rs` | `TorrentBackend` trait, shared types, `StubTorrentBackend` fallback. |
| `torrent/rqbit.rs` | librqbit engine implementation. |
| `torrent/scrape.rs` | HTTP (BEP 48) + UDP (BEP 15) tracker scrape. |
| `torrent/media.rs` | MKV metadata parsing (disk + stream). |
| `torrent/ebml.rs` | EBML primitives + TimestampScale probe. |
| `torrent/subtitles.rs` | Live EBML subtitle extractor + tap registry. |
| `torrent/source/` | `mod.rs`, `http.rs`: external `FileSource`/`SourceRegistry`/`SourceReader` overlay and HTTP webseed source. |
| `torrent/stream_server.rs` | Loopback HTTP streaming with Range + subtitle tap. |
| `torrent/library.rs` | Library persistence. |
| `net/` | `doh.rs`, `mod.rs`, `nat.rs`, `probe.rs`: DoH resolver, shared HTTP clients + dynamic CORS, NAT-PMP/UPnP, incoming-connection probe. |
| `proxy.rs` | W2G / CORS proxy helpers + AniList session. |
| `tray.rs` | System tray. |
| `verify.rs` | AniList captcha verification. |
| `main.rs` | Binary entry point. |

## Frontend modules (`interface/src`)

| Area | Responsibility |
|------|----------------|
| `routes/app/*` | Pages: home, player, client/*, settings/*, chat, w2g, search, schedule, profile. |
| `routes/setup/*` | First-run setup wizard. |
| `lib/modules/torrent` | Torrent client UI state & API. |
| `lib/modules/anilist` | AniList GraphQL client. |
| `lib/modules/auth` | OAuth flows. |
| `lib/modules/extensions` | Extension system. |
| `lib/modules/irc` | Global IRC chat. |
| `lib/modules/w2g` | Watch Together P2P. |
| `lib/modules/settings` | Settings store. |
| `lib/modules/notifications` | AniList release feed, persisted notifications, read state, dedupe. |
| `routes/app/notifications/+page.svelte` | Release Notifications tab with read/clear actions; the unread badge is in `sidebarlist.svelte`. |
| `lib/modules/watchHistory` + `routes/app/history` | Local watch history, merged with AniList activity. |
| `lib/modules/settings/search` + `components/settings/searchIndex` | Settings search, indexed from the card markup. |
| `lib/modules/sleep` + `src-tauri/src/sleep.rs` | Sleep timer, temporary speed limit and moon-badged icons. |
| `lib/modules/torrent/translateQueue` | Paced, retrying queue for subtitle translation. |
| `lib/components/ui/player` | Player + subtitles (JASSUB) and cast session UI. |
| `lib/components/ui/torrentclient` | Torrent client UI. |

## Key data flows

### Media playback
1. Frontend resolves a file → `mediaInfo.file.url` = `http://127.0.0.1:{port}/stream/...`.
2. `<video src=url>` (or MediaBunny) issues Range requests.
3. `stream_server::stream_handler` serves bytes via `open_file_stream` (`SourceReader` when an HTTP webseed is registered, otherwise librqbit).
4. `TapReader` tees every byte into `SubtitleTapRegistry`.

### Embedded subtitles
1. `native.subtitles(hash, id)` → `torrent_subtitles` command.
2. Backend spawns `run_subtitle_extractor`: parses metadata (stream), then reads the whole file sequentially, emitting cues via `publish_cues`.
3. Cues arrive at frontend as `torrent://subtitle` events → `processChunk`.

### Watch Together
1. Host creates lobby → P2P swarm via `p2pt`.
2. Peers receive `media` event → `server.playHash` → backend adds torrent + plays.
3. Host broadcasts `player` state; guests sync with 2s tolerance.

### Global chat
1. Frontend connects to `irc.hybridirc.com:7002` (TLS) via `@thaunknown/web-irc`.
2. Channel `#hayase-4e63ad915`. AniList-linked identity. The channel name is retained
   until a replacement community channel exists; the product name is now `Anesa`.

### Release notifications
1. `startReleaseFeed()` subscribes to the AniList `UserLists` cache and polls
   `network-only` every 15 minutes while the app is visible and online.
2. `buildReleaseNotifications()` derives the latest aired, unwatched weekly episode
   from `nextAiringEpisode`; `mergeNotifications()` dedupes by
   `mediaId:episode:sub` and preserves read state.
3. `routes/app/notifications/+page.svelte` renders the persisted list and exposes mark-one/all-read
   and clear actions; the sidebar bell shows the unread count.

### Casting
1. `native.getDisplays()` invokes `cast_discover`; the backend browses
   `_googlecast._tcp.local.` and emits `native://displays` plus a current snapshot.
2. Selecting a display calls `native.castPlay(host, hash, id, media)`; the bridge maps
   `media.contentId` to `cast_play`, and `Sessions::play` launches `CC1AD845` and sends
   a CASTV2 `LOAD`.
3. `cast_close` stops the receiver and forgets the session. Status/pause/seek and
   DLNA are not implemented yet.

## File index

See [`FILES.md`](FILES.md) for the complete per-file listing.
