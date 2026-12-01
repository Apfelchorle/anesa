# Anesa Feature Map

Reference map of the codebase: features, key files, and status/notes.
Generated for planning rebrand and feature work.

## 1. App shell & lifecycle

| Feature | Key files | Notes |
|---|---|---|
| Tauri 2 + SvelteKit frontend | `src-tauri/src/lib.rs`, `interface/` | Hash router (`router.type: 'hash'`), static adapter |
| Native bridge | `bridge/native-bridge.ts`, `interface/src/lib/modules/native.ts` | `window.native` contract; browser fallbacks in native.ts |
| Setup wizard | `interface/src/routes/setup/*` | network, storage, extensions |
| Deep links | `src-tauri/src/protocol.rs`, `lib.rs` | `hayase://` scheme (migrate to `anesa://`) |
| Tray | `src-tauri/src/tray.rs` | hide-to-tray on close |
| Updater | `commands.rs` (check_update) | disabled (pubkey empty) |
| Devtools | `commands.rs` open_ui_devtools | debug builds only |

## 2. Anime tracking

| Feature | Key files | Notes |
|---|---|---|
| AniList (GraphQL) | `interface/src/lib/modules/anilist/*`, `urql-client.ts` | search, lists, seasonal schedule, relations, threads, trailers |
| MyAnimeList | `auth/mal.ts` | OAuth code flow |
| Kitsu | `auth/kitsu.ts` | auth broken (TODO:475) |
| SIMKL | `auth/simkl.ts` | API key scoped |
| Auth shared | `auth/client.ts`, `auth/index.ts`, `auth/local.ts`, `auth/util.ts` | |
| Search modal | `interface/src/lib/components/SearchModal.svelte` | |
| Anime detail page | `routes/app/anime/[id]/*` | cover, banner, episodes, threads |
| Schedule | `routes/app/schedule/+page.svelte` | |
| Home | `routes/app/home/+page.svelte` | |
| Tracking lists | via anilist client | list editor, auto-mark completed (partial) |
| Image search | not implemented | trace.moe proxied; needs UI |
| Dub/sub tracking | not implemented | Shiru parity gap |
| Prefer Dubs | not implemented | Shiru parity gap |

## 3. Torrent client

| Feature | Key files | Notes |
|---|---|---|
| Engine (librqbit) | `src-tauri/src/torrent/rqbit.rs`, `mod.rs` | |
| Library persistence | `torrent/library.rs` | |
| Media info | `torrent/media.rs` | |
| Stream server (HTTP Range) | `torrent/stream_server.rs` | 127.0.0.1 loopback |
| EBML subtitle extraction | `torrent/ebml.rs`, `torrent/subtitles.rs` | live from stream |
| Commands | `commands.rs` (torrent_*) | add/list/delete/files/peers/trackers/etc. |
| Frontend client | `interface/src/lib/modules/torrent/*`, `interface/src/lib/components/ui/torrentclient/*` | overview, library, files, peers, trackers, downloads |
| Speed limits / dirs | settings client page | |
| File manager | partial (torrent library only) | generalize for Shiru parity |

## 4. Media player

| Feature | Key files | Notes |
|---|---|---|
| Player component | `interface/src/lib/components/ui/player/player.svelte` | HTML5 + MediaBunny fallback |
| Subtitles | `player/subtitles.ts`, `player/mediahandler.svelte` | ASS/SSA via JASSUB |
| Chapters | `player/chapters.ts` | seekbar integration partial |
| PiP | `player/pip.ts`, `PictureInPicture.svelte` | |
| External player | `player/externalplayer.svelte`, `commands.rs` spawn_player | |
| Stats | `player/statsfornerds.svelte` | |
| Volume | `player/volume.svelte` | no boost >100% yet |
| Seekbar | `player/seekbar.svelte` | |
| Thumbnailer | `player/thumbnailer.ts` | |
| Keybinds | `player/keybinds.svelte`, `player/maps.ts` | drag-drop, in-player only |
| Options menu | `player/options.svelte` | |
| Cast | `player/castplayer.svelte`, `chromecast.ts` | |
| Resolver | `player/resolver.ts` | anidb episode mapping TODO |

## 5. Watch Together (W2G)

| Feature | Key files | Notes |
|---|---|---|
| Lobby | `interface/src/lib/modules/w2g/*`, `routes/app/w2g/*` | P2P WebRTC, sync, chat, invite links |
| Events | `w2g/events.ts` | |

## 6. Chat (IRC)

| Feature | Key files | Notes |
|---|---|---|
| IRC client | `interface/src/lib/modules/irc/*` | #hayase channel on hybridirc |
| Route | `routes/app/chat/+page.svelte` | AniList-linked avatars |

## 7. Extensions & plugins

| Feature | Key files | Notes |
|---|---|---|
| Extensions manager | `interface/src/lib/modules/extensions/*`, `extensions.svelte` | storage flag TODO (change to false) |
| Worker shim | `extensions/worker.ts`, `src-tauri/tests/bridge-shim.mjs` | |
| Plugin system | `commands.rs` plugin_* (stubbed) | |
| Install route | `routes/app/extensions/install/[...url]` | |

## 8. Settings

| Page | File | Notes |
|---|---|---|
| Layout/nav | `settings/+layout.svelte`, `SettingsNav.svelte` | |
| Main | `settings/+page.svelte` | redirects to player on md |
| Player | `settings/player/+page.svelte` | |
| Client | `settings/client/+page.svelte` | download dir, speed limits |
| Interface | `settings/interface/+page.svelte` | |
| Extensions | `settings/extensions/+page.svelte` | |
| Plugins | `settings/plugins/+page.svelte` | |
| Accounts | `settings/accounts/+page.svelte` | AniList/MAL/Kitsu/SIMKL |
| App | `settings/app/+page.svelte` | import/export/reset, debug, verify AniList images |
| Changelog | `settings/changelog/+page.svelte` | |
| Debug | `routes/app/debug/+page.svelte` | |

## 9. Auth

| Tracker | File | Notes |
|---|---|---|
| AniList | `auth/index.ts` (via urql) | OAuth code flow (fixed type cast) |
| MAL | `auth/mal.ts` | |
| Kitsu | `auth/kitsu.ts` | broken (TODO) |
| SIMKL | `auth/simkl.ts` | |
| Local | `auth/local.ts` | |
| Client | `auth/client.ts` | |
| Util | `auth/util.ts` | |

## 10. Images & proxy

| Feature | Key files | Notes |
|---|---|---|
| Image resolver | `interface/src/lib/modules/images.ts` | direct-first + proxy fallback + blob cache |
| Load component | `interface/src/lib/components/ui/img/load.svelte` | |
| Avatar image | `interface/src/lib/components/ui/avatar/avatar-image.svelte` | asChild fallback |
| Rust proxy | `src-tauri/src/proxy.rs` | allowlist, AniList browser profile, session cookies |
| init-bridge | `src-tauri/init-bridge.js` | fetch shim |
| Bridge shim test | `src-tauri/tests/bridge-shim.mjs` | |
| Captcha verify | `src-tauri/src/verify.rs`, settings app page | open webview, capture cf_clearance |

## 11. Other modules

| Module | File | Notes |
|---|---|---|
| Settings store | `settings/index.ts`, `settings.ts`, `defaults.ts`, `supports.ts`, `util.ts` | |
| Navigate | `navigate.ts` | dragScroll, keywrap |
| Idle | `idle.ts` | IdleDetector (non-standard API) |
| Online | `online.ts` | |
| Remote | `remote.ts` | |
| Gamepad | `gamepad.ts` | |
| Chromecast | `chromecast.ts` | |
| GeoIP | `geoip/*` | |
| Update | `update.ts` | checkUpdate (fixed type cast) |
| Watch progress | `watchProgress.ts` | |
| Target | `target.ts` | |

## 12. Rust backend modules

| Module | File | Notes |
|---|---|---|
| Commands | `commands.rs` | Tauri command surface (~40 commands) |
| Events | `events.rs` | |
| Player state | `player.rs` | |
| Protocol | `protocol.rs` | deep links |
| Proxy | `proxy.rs` | CORS proxy + AniList session |
| Security | `security.rs` | URL validation, host allowlist |
| Settings | `settings.rs` | AppSettings, migration |
| Torrent | `torrent/*` | rqbit, library, media, stream_server, subtitles, ebml |
| Tray | `tray.rs` | |
| Verify | `verify.rs` | AniList captcha verification |

## 13. Known gaps vs Shiru (from roadmap)

- Dub/sub tracking, Prefer Dubs
- Notifications center
- Keybindings in Settings (exists in player only)
- Profiles
- Discord Rich Presence
- Image search (trace.moe proxied, no UI)
- Home page builder
- Filler/recap skip + autoplay next
- Miniplayer + volume boost
- Thumbnail generation + chapter seekbar
- Per-series subtitle memory + CJK fallback
- External subtitles
- File manager
- Offline mode
- Mobile (Android)

## 14. Tech debt / TODOs

See `grep TODO/FIXME` results; key items:
- `commands.rs:307` accent color OS detection
- `resolver.ts:244` anidb episode mapping
- `kitsu.ts:475` auth broken
- `urql-client.ts:306` customlists
- `extensions/storage.ts:352` storage flag
- `patches/debug.ts` XXX stub
- `mediahandler.svelte:103` inefficient
- `table.svelte:136` missing data log
- `Shadow.svelte:65` user profiles
- `authorize/+page.svelte:14` isIOS checks

---

*This map should be updated as features are added/changed.*
EOF
echo "written"; wc -l /home/agent/workspace/anesa/documentation/FEATURE_MAP.md