# Anesa Feature Map

Reference map of the codebase: features, key files, and current status.
Last verified: 2026-12-06 against PR #37 and the published `v6.5.68` release.

Legend: ✅ implemented · ⚠️ partial · ❌ missing · 🚫 deferred.

## 1. App shell & lifecycle

| Feature | Key files | Notes |
|---|---|---|
| Tauri 2 + SvelteKit frontend | `src-tauri/src/lib.rs`, `interface/` | Hash router, static adapter |
| Native bridge | `src-tauri/init-bridge.js`, `interface/src/lib/modules/native.ts` | Active `window.native` contract; browser fallbacks in `native.ts`. The stale `bridge/native-bridge.ts` was removed. |
| Setup wizard | `interface/src/routes/setup/*` | network, storage, extensions |
| Deep links | `src-tauri/src/protocol.rs`, `lib.rs` | `hayase://` + `anesa://` alias (`hayase://` retained for OAuth redirects) |
| Tray | `src-tauri/src/tray.rs` | hide-to-tray on close |
| Updater | `commands.rs` (`check_update`) | disabled; opens the GitHub release page |
| Devtools | `commands.rs` (`open_ui_devtools`) | debug builds |

## 2. Anime tracking

| Feature | Key files | Notes |
|---|---|---|
| AniList (GraphQL) | `interface/src/lib/modules/anilist/*`, `urql-client.ts` | search, lists, seasonal schedule, relations, threads, trailers |
| MyAnimeList | `auth/mal.ts` | OAuth code flow |
| Kitsu | `auth/kitsu.ts` | auth still has a known TODO |
| SIMKL | `auth/simkl.ts` | API key scoped |
| Auth shared | `auth/client.ts`, `auth/index.ts`, `auth/local.ts`, `auth/util.ts` | |
| Search modal | `interface/src/lib/components/SearchModal.svelte` | |
| Anime detail page | `routes/app/anime/[id]/*` | cover, banner, episodes, threads |
| Schedule | `routes/app/schedule/+page.svelte` | seasonal schedule only; no dub dates |
| Home | `routes/app/home/+page.svelte` | hardcoded sections |
| Tracking lists | via AniList client | list editor, auto-mark completed (partial) |
| Image search | `routes/app/search/+page.svelte`, `lib/utils.ts` | trace.moe wired into search |
| Dub/sub tracking | not implemented | provider-neutral design in `DUB_SUB_NOTIFICATIONS.md` |
| Prefer Dubs | not implemented | M2 slice B |
| Release notifications | ⚠️ sub-only in-app feed | `modules/notifications.ts`, `NotificationCenter.svelte`; 15-minute foreground poll, read state, dedupe, no OS/batching/filters/dub |

## 3. Torrent client

| Feature | Key files | Notes |
|---|---|---|
| Engine (librqbit) | `src-tauri/src/torrent/rqbit.rs`, `mod.rs` | |
| Library persistence | `torrent/library.rs` | |
| Media info | `torrent/media.rs` | |
| Stream server (HTTP Range) | `torrent/stream_server.rs` | 127.0.0.1 loopback |
| EBML subtitle extraction | `torrent/ebml.rs`, `torrent/subtitles.rs` | live from stream |
| Protocol status | `torrent/mod.rs`, `commands.rs` | DHT, LSD, PEX, NAT, forwarding, persisting, streaming |
| Tracker scrape | `torrent/scrape.rs` | HTTP BEP 48 + UDP BEP 15 |
| Incoming-connection probe | `net/probe.rs`, `net/nat.rs` | DHT announce + NAT-PMP/UPnP mapping |
| Commands | `commands.rs` (`torrent_*`) | add/list/delete/files/peers/trackers/etc. |
| Frontend client | `interface/src/lib/modules/torrent/*`, `components/ui/torrentclient/*` | overview, library, files, peers, trackers, downloads |
| Speed limits / dirs | settings client page | |
| HTTP webseeds | `torrent/source/mod.rs`, `torrent/source/http.rs`, `rqbit.rs` | `SourceReader` overlay + `create_http_webseed` |
| NZB/NNTP | not implemented | Phase 4 product gate |
| File manager | partial (torrent library only) | generalize for Shiru parity |

## 4. Media player

| Feature | Key files | Notes |
|---|---|---|
| Player component | `interface/src/lib/components/ui/player/player.svelte` | HTML5 + MediaBunny fallback |
| Subtitles | `player/subtitles.ts`, `player/mediahandler.svelte` | ASS/SSA via JASSUB |
| External subtitles | `player/subtitles/*` | VTT/SSA/ASS/SUB/TXT, CJK/Noto fallback, delay |
| Per-series subtitle memory | `player/subtitles.ts` | persisted per `mediaId` in `localStorage` |
| Chapters | `player/chapters.ts` | chapter-aware seekbar |
| PiP | `player/pip.ts`, `PictureInPicture.svelte` | |
| Miniplayer | `player/player.svelte`, `castplayer.svelte` | drag/hide |
| Thumbnail scrubbing | `player/thumbnailer.ts` | |
| Autoplay next | `player/player.svelte` | `playerAutoplay` |
| Filler/recap skip | `player/player.svelte` | `playerSkipFiller` + AniSkip |
| Keybinds | `player/keybinds.svelte`, `player/maps.ts` | drag-and-drop, in-player only |
| Volume | `player/volume.svelte`, `player/player.svelte`, `bunny/audioOutput.ts` | Web Audio boost up to 200% |
| External player | `player/externalplayer.svelte`, `commands.rs` (`spawn_player`) | mpv/VLC |
| Cast | `player/castplayer.svelte`, `chromecast.ts`, `src-tauri/src/cast/*` | ⚠️ Chromecast mDNS + CASTV2 play/stop; no pause/seek/status/metadata/DLNA; PresentationRequest is fallback only |
| Stats | `player/statsfornerds.svelte` | |
| Resolver | `player/resolver.ts` | AniDB episode mapping TODO |

## 5. Watch Together (W2G)

| Feature | Key files | Notes |
|---|---|---|
| Lobby | `interface/src/lib/modules/w2g/*`, `routes/app/w2g/*` | P2P WebRTC, sync, chat, invite links |
| Events | `w2g/events.ts` | |

## 6. Chat (IRC)

| Feature | Key files | Notes |
|---|---|---|
| IRC client | `interface/src/lib/modules/irc/*` | `#hayase-4e63ad915` channel on hybridirc |
| Route | `routes/app/chat/+page.svelte` | AniList-linked avatars |

## 7. Extensions & plugins

| Feature | Key files | Notes |
|---|---|---|
| Extensions manager | `interface/src/lib/modules/extensions/*`, `extensions.svelte` | working; storage flag TODO |
| Worker shim | `extensions/worker.ts`, `src-tauri/tests/bridge-shim.mjs` | |
| Plugin host | `commands.rs` plugin stubs, `settings/plugins/+page.svelte` | not implemented; page is labeled |
| Install route | `routes/app/extensions/install/[...url]` | |

## 8. Settings

| Page | File | Notes |
|---|---|---|
| Layout/nav | `settings/+layout.svelte`, `SettingsNav.svelte` | |
| Main | `settings/+page.svelte` | redirects to player on md |
| Player | `settings/player/+page.svelte` | autoplay, skip filler, subtitles, volume |
| Client | `settings/client/+page.svelte` | download dir, speed limits, remote access, NZB; remote host core landed (CA UX/callbacks remain), NZB unsupported |
| Interface | `settings/interface/+page.svelte` | themes, Discord RPC, release-notification toggle; ANGLE labeled unsupported |
| Extensions | `settings/extensions/+page.svelte` | |
| Plugins | `settings/plugins/+page.svelte` | labeled unsupported |
| Accounts | `settings/accounts/+page.svelte` | AniList/MAL/Kitsu/SIMKL |
| App | `settings/app/+page.svelte` | import/export/reset, debug, verify AniList images |
| Changelog | `settings/changelog/+page.svelte` | |
| Debug | `routes/app/debug/+page.svelte` | |

## 9. Auth

| Tracker | File | Notes |
|---|---|---|
| AniList | `auth/index.ts` (via urql) | OAuth code flow |
| MAL | `auth/mal.ts` | |
| Kitsu | `auth/kitsu.ts` | known auth TODO |
| SIMKL | `auth/simkl.ts` | |
| Local | `auth/local.ts` | |
| Client | `auth/client.ts` | |
| Util | `auth/util.ts` | |

## 10. Images & proxy

| Feature | Key files | Notes |
|---|---|---|
| Image resolver | `interface/src/lib/modules/images.ts` | direct-first + proxy fallback + blob cache |
| Load component | `components/ui/img/load.svelte` | |
| Avatar image | `components/ui/avatar/avatar-image.svelte` | asChild fallback |
| Rust proxy | `src-tauri/src/proxy.rs` | allowlist, AniList browser profile, session cookies |
| init-bridge | `src-tauri/init-bridge.js` | fetch shim |
| Bridge shim test | `src-tauri/tests/bridge-shim.mjs` | |
| Captcha verify | `src-tauri/src/verify.rs`, settings app page | open webview, capture `cf_clearance` |

## 11. Other modules

| Module | File | Notes |
|---|---|---|
| Settings store | `settings/index.ts`, `settings.ts`, `defaults.ts`, `supports.ts`, `util.ts` | |
| Navigate | `navigate.ts` | dragScroll, keywrap |
| Idle | `idle.ts` | IdleDetector (non-standard API) |
| Online | `online.ts` | |
| Remote | `remote.ts` | frontend client; host core in `src-tauri/src/remote/*` (CA UX/callbacks remain) |
| Gamepad | `gamepad.ts` | |
| Chromecast | `chromecast.ts` | PresentationRequest fallback; Tauri bridge/native CASTV2 is primary |
| Notifications | `notifications.ts` | AniList sub release feed, persisted read state, dedupe, foreground poll |
| GeoIP | `geoip/*` | |
| Update | `update.ts` | checkUpdate |
| Watch progress | `watchProgress.ts` | |
| Target | `target.ts` | |

## 12. Rust backend modules

| Module | File | Notes |
|---|---|---|
| Commands | `commands.rs` | Tauri command surface (includes Discord RPC, HTTP webseed, and cast commands) |
| Cast | `cast/*` | mDNS discovery, CASTV2 transport/session, `cast_discover`/`cast_play`/`cast_close` |
| Discord RPC | `discord.rs` | dedicated IPC thread, 2 s debounce, reconnect/backoff |
| Events | `events.rs` | |
| Macros | `macros.rs` | `warn_once!` for intentionally unsupported commands |
| Player state | `player.rs` | |
| Protocol | `protocol.rs` | deep links |
| Proxy | `proxy.rs` | CORS proxy + AniList session |
| Remote | `remote/*` | abslink protocol, TLS/CA, mDNS/NAT, HTTPS server, torrent API |
| Security | `security.rs` | URL validation, host allowlist, path/SSRF guards |
| Settings | `settings.rs` | `AppSettings`, migration |
| Net | `net/*` | DoH, dynamic CORS, NAT, incoming probe |
| Torrent | `torrent/*` | rqbit, source overlay (`source/*`), library, media, stream_server, subtitles, ebml, scrape |
| Tray | `tray.rs` | |
| Verify | `verify.rs` | AniList captcha verification |

## 13. Remaining gaps vs Shiru

- Dub/sub tracking + Prefer Dubs + audio labels
- Notification polish: OS notifications, batching, filters, dub dates, tray badge
- Multiple profiles
- Custom home sections + RSS
- File manager / manual re-identify
- Offline media mode
- NZB; remote-access CA UX/callbacks; cast controls/metadata/DLNA; plugins (Phase 8, deferred)
- Mobile/TV

## 14. Tech debt / TODOs

- `player/resolver.ts` AniDB episode mapping
- `auth/kitsu.ts` auth TODO
- `anilist/urql-client.ts` custom lists
- `extensions/storage.ts` storage flag
- `player/mediahandler.svelte` full-file read is inefficient but safe
- Unit tests cover images, watch progress, and release notifications; expand around M2/casting
- `AppError` and keychain-backed auth tokens remain Phase 9 work

---

*Update this map when features or paths change.*
