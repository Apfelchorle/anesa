# Backend parity plan: Tauri/Rust vs Electron

> Status: Phases 0–3, Discord RPC, Phase 5 polish, remote-access core, and
> Chromecast discovery/playback implemented · 2026-12-06
>
> Frontend reference: `hayase-app/interface@58ddd88a` (v6.5.68)
> Backend reference: `hayase-app/electron@9bdd15b` + `hayase-app/torrent-client@f6d0e38`
> Anesa backend: `src-tauri/` (Tauri 2, librqbit 9.1)
>
> This plan covers the native/backend work needed to match the Electron app. It is
> deliberately implementation-oriented: each phase lists the files to add or change,
> the upstream code to port, and the acceptance checks.
>
> Frontend status: the missing upstream navigation fix (`c2c6a54b`) is ported on
> `fix/navigation-in-forms`; the backend plan is independent of that PR.

## Confirmed scope (updated 2026-12-06)

| Decision | Choice |
|---|---|
| Platform priority | **Windows first**, macOS/Linux kept buildable |
| Remote access | **In scope** — protocol/TLS/discovery/server core landed; CA UX and remote casting callbacks remain |
| Casting | **In scope** — Chromecast discovery/playback landed; controls, metadata/tracks, and DLNA remain |
| Plugins (Phase 8) | **Deferred** until the rest of the app is finished; Phase 9 comes first |
| Updater | **Open the release page**; no signed in-app updater for now |
| Usenet/NZB | **Deferred** until after Phase 3; settings stay visible but labeled (see §7) |
| DoH scope | Rust HTTP clients only; the webview network stack is not configurable |

## 0. TL;DR

The `window.native` contract is **complete on paper**: all 72 methods in
`native/index.ts` are exposed by `src-tauri/init-bridge.js`. The problem is what
happens behind them.

- **1 method hard-fails**: `createNZB`.
- **Stubs that remain**: plugins, GPU/transparency, endpoint switching, debug/profile.
  User-triggered stubs reject with a clear error; startup-safe ones log once.
- **Casting is partial, not a stub**: discovery, CASTV2 launch/load/close, commands,
  bridge, and player UI are wired. Pause/seek/status, metadata/tracks/subtitles, and
  DLNA remain.
- **Remote access is partial, not absent**: protocol, TLS, mDNS/NAT, server, API
  surface, and remote subtitle callbacks exist. CA install UX and remote casting
  callbacks remain.
- **Several methods are partial**: accent color is hard-coded on unsupported Linux
  portal versions, and media-session calls only reach the browser API plus Discord.
- **Plugins have no backend**: Phase 8 stays deferred behind Phase 9.

Recommended order:

1. **DoH + dynamic CORS + contract tests** — implemented.
2. **Torrent correctness**: protocol status, tracker scrape, incoming-connection test —
   implemented.
3. **HTTP webseeds** (overlay reader) — implemented; **NZB/NNTP** deferred to Phase 4 decision gate.
4. **Discord RPC** (implemented) **+ desktop polish** (accent color, dead method cleanup).
5. **Remote access core** (implemented) and **Chromecast playback** (implemented);
   finish remote UX/callbacks and cast controls/metadata/DLNA.
6. **Phase 9 cleanup and security first**, then **M2 dub/sub + notifications**.
7. **Phase 8 plugins** only after the rest of the app is finished.

### Upstream delta since the fork

`hayase-app/electron` has 7 commits after 2026-11-19. Only two are functional:

| Commit | Subject | Relevance |
|---|---|---|
| `03c1445` | `fix: improve NNTP speeds and reliablity` | Applies once NZB exists (Phase 4); upstream changes are in `torrent-client/webseed/nzb.ts`. |
| `9bdd15b` | `fix: improve dns block bypass` | Informs Phase 1: broaden the DNS failure regex to `ADDRESS_INVALID`/`CONNECTION_REFUSED` and fall back to `https://1.1.1.1/dns-query`. |
| `1ca45fc`, `2df9f28`, `f73c654`, `19c14aa`, `347f467` | CI/deps/lockfile | Nothing to port. |

The rest of the backend gap is older feature work in `torrent-client` (webseeds,
NZB, DoH, host/remote access, Chromecast/DLNA) and `electron` (`discord.ts`,
`plugins.ts`, `updater.ts`), not recent commits.

## 1. How the backend differs from Electron

Electron has capabilities Tauri does not expose directly:

| Electron capability | Tauri reality | Consequence |
|---|---|---|
| `session.webRequest.onHeadersReceived` to add CORS headers | No equivalent webview API | Route CORS-blocked hosts through the Rust proxy; extend its allowlist dynamically. |
| `app.configureHostResolver({ secureDnsServers })` | WebView network stack is not configurable | Apply DoH in Rust HTTP clients. The bundled UI does not need DNS to start, so Electron's "DNS block bypass on app load" is largely N/A. |
| `session.extensions.loadExtension` (Chrome extensions) | WebView2 only (Windows), WKWebView/WebKitGTK no | Cross-platform plugin parity requires a custom extension runtime, not a port. |
| `utilityProcess` + `torrent-client` (WebTorrent) | In-process librqbit | Webseeds/NZB need a Rust source layer, not a cherry-pick. |
| `electron-updater` | `tauri-plugin-updater` (currently disabled) | Decide between signed in-app updates and "open release page". |

`transparency`, `setExperimentalGPU`, and `updateToNewEndpoint` are present in the
`native` type but are **not implemented in Electron's preload either**. They are dead
contract entries. Keep them as logged stubs until the shared `Native` contract drops
them, so the bridge contract test stays honest.

## 2. Method-level inventory

Legend: **OK** = functional; **PARTIAL** = works but differs from Electron;
**STUB** = no-op or placeholder; **FAIL** = rejects/errors.

### 2.1 Torrent / media

| Method | Status | Gap |
|---|---|---|
| `addTorrent`, `activeTorrents`, `torrentInfo`, `fileInfo`, `peerInfo` | OK | Core librqbit flows. |
| `library`, `cachedTorrents`, `rescanTorrents`, `deleteTorrents`, `removeBackgroundTorrents` | OK | Persistence is custom but compatible. |
| `attachments`, `tracks`, `chapters`, `subtitles` | OK | Matroska/EBML extraction is implemented. |
| `checkAvailableSpace` | OK | |
| `checkIncomingConnections` | OK | DHT announce plus NAT-PMP/UPnP mapping; returns `true` only after an inbound DHT request is observed. |
| `protocolStatus` | OK | DHT, LSD, PEX, NAT, forwarding, persisting, and per-torrent streaming are backed by real session state. |
| `trackers` | OK | HTTP (BEP 48) and UDP (BEP 15) scrape with per-tracker failure flags. |
| `updatePeerCounts` | OK | Scrapes public trackers; `downloaded` is real, not always `"0"`. |
| `createNZB` | FAIL | Returns "NZB webseed support is not implemented". |
| `createHTTPWebSeed` | OK | `SourceRegistry` + `HttpSource` overlay in `rqbit.rs` (`open_seekable_file_stream`). |
| `downloadProgress` / `updateProgress` | OK | Emits Tauri events. |
| `debug`, `profile` | STUB | Intentionally unsupported; `warn_once!` logs the first call. |

### 2.2 Networking / settings

| Method | Status | Gap |
|---|---|---|
| `setDOH` | OK | Persists the URL and rebuilds the Rust HTTP clients with a DoH resolver. Webview-originated requests still use the OS resolver unless they go through the proxy. |
| `enableCORS` | OK | Adds validated exact hosts to a runtime proxy allowlist and updates the bridge/extension-worker proxy maps. |
| `unsafeUseInternalALAPI` | STUB | Rejects with a clear error; the settings action shows a toast. Electron relaunches with `--use-internal-al-api` and rewrites AniList requests. |
| `updateToNewEndpoint` | STUB | Dead contract entry (not in Electron preload); rejects if called. |
| `setExperimentalGPU` | STUB | Dead contract entry; logs once and resolves. |
| `transparency` / `defaultTransparency` | STUB | `defaultTransparency` returns `false`; `transparency` logs once and resolves. Dead in Electron preload. |
| `accentColor` | OK | Queries Windows DWM `ColorizationColor`, macOS `AppleAccentColor`, or Linux `org.freedesktop.portal.Settings` `accent-color`; falls back to `#ffffff`. |
| `checkUpdate`, `updateReady`, `updateAndRestart` | OK (chosen) | GitHub release check only; `updateAndRestart` opens the release page. Unused `tauri-plugin-updater` has been removed. |

### 2.3 Desktop / integrations

| Method | Status | Gap |
|---|---|---|
| `toggleDiscordDetails` | OK | Backed by `src-tauri/src/discord.rs`; UI toggle enabled. |
| `setMediaSession`, `setPositionState`, `setPlayBackState`, `setActionHandler` | OK / PARTIAL | Browser `navigator.mediaSession` plus Discord RPC forwarding via `DiscordState`. OS media controls via webview; verify per platform. |
| `getDisplays`, `castPlay`, `castClose` | PARTIAL | Chromecast mDNS discovery, CASTV2 launch/load/close, Tauri commands, bridge event/snapshot delivery, and player wiring exist. No pause/seek/status/volume, media metadata/tracks/subtitles, DLNA, or remote-access callbacks. |
| `pluginList`, `pluginImport`, `pluginDelete`, `pluginPopup` | STUB | No extension host. `pluginList` returns `[]`; import/delete/popup reject; the settings page is labeled. |
| `authAL`, `authMAL` | OK | Implemented via `hayase://authorize` deep links in `init-bridge.js`. |
| `share` | OK | `navigator.share` fallback. |
| `navigate`, `errors`, `getLogs`, `getDeviceInfo`, `openUIDevtools`, `openTorrentDevtools` | OK | |
| `version`, window controls, `selectPlayer`, `selectDownload`, `spawnPlayer`, `setZoom`, `setHideToTray`, `restart` | OK | |
| `setAngle` | PARTIAL | Persists the value but does not apply it (WebView2/WebKitGTK select ANGLE at startup); UI is labeled unsupported. |

### 2.4 Settings with no implementation

| Setting | Current behavior |
|---|---|
| `remoteAccess` (`off` / `local` / `localAndRemote`) | Implemented in Phase 6: HTTPS host with per-install CA, pairing key, mDNS, optional NAT mapping, and torrent API proxying. The UI selector is enabled. |
| `nzbDomain`, `nzbPort`, `nzbLogin`, `nzbPassword`, `nzbPoolSize` | Stored; UI is labeled unsupported and `createNZB` fails. Decision deferred until Phase 4. |
| `doh` | Applied to Rust HTTP clients (`net::DohResolver`). |

## 3. Architecture decisions

### 3.1 DoH belongs in Rust HTTP clients, not the webview

A `reqwest::dns::Resolve` backed by a DoH JSON resolver is installed on the shared
Rust clients:

- `src-tauri/src/proxy.rs` (metadata/API proxy)
- `commands.rs::check_update`
- future HTTP webseed and NZB fetch code

Known providers are bootstrapped with `ClientBuilder::resolve(host, provider_ip)` so
the request keeps the real hostname for TLS SNI and certificate validation. Answers
are cached by TTL, with negative caching for NXDOMAIN/NODATA. On a transport error the
resolver falls back to the system resolver and logs at debug level. Direct `fetch()`
calls from the webview still use the OS resolver; anything that must honour DoH goes
through `proxy_fetch`.

Electron's `onErrorOccurred` fallback (`ERR_NAME_NOT_RESOLVED` → switch to
`https://1.1.1.1/dns-query` and reload) is mostly irrelevant because Anesa serves the
UI from local assets. The Rust-side fallback covers proxy requests instead.

### 3.2 CORS: dynamic proxy allowlist, not header rewriting

`enableCORS(urls)` adds exact hosts to a runtime allowlist used by `proxy_fetch`.
The bridge adds those hosts to its `PROXY_HOSTS` map, and extension workers receive
the same list so their fetch shim routes requests through Rust in the first place.

Security rules:

- `https:` only.
- Exact host, no wildcards, no userinfo, no path-based trust.
- Cap the list at 32 hosts and log additions.
- Reject all IP literals, `localhost`, `.local`, and single-label hosts.
- `PublicResolver` filters loopback/private/link-local/CGNAT addresses from every
  Rust-side lookup, so a DNS name cannot rebind the proxy onto a local service.
- The list is per-session, matching Electron.

### 3.3 Webseeds/NZB: a source overlay in front of librqbit

librqbit 9.1 has no webseed option in `AddTorrentOptions`, and its piece picker will
not mark pieces complete from an external source. Do **not** try to fake a peer.

Instead, add a file-source overlay used by the stream server:

```text
open_seekable_file_stream(hash, file_id)
  ├─ source registered?  → SourceReader (HTTP range / NNTP articles)
  └─ otherwise           → librqbit handle.stream(file_id)
```

`SourceReader` implements `AsyncRead + AsyncSeek` with a pending-fetch state machine
and a small chunk cache (e.g. 4–8 MiB). `read_file_range` uses the same path, so
subtitle/metadata extraction works without special cases. If the source fails, fall
back to the librqbit stream for hybrid torrents.

This keeps the existing HTTP Range server, token auth, subtitle tap, and file
metadata intact. Progress/stat reporting for source-backed files is approximate;
document that.

### 3.4 Plugins are a product decision, not a port

Electron's plugin host is Chrome's extension engine. Tauri cannot load Chrome
extensions on macOS/Linux. Options:

1. **Windows-only WebView2 extensions** — not acceptable for a cross-platform app.
2. **Custom extension runtime** — reuse the existing extension worker
   (`interface/src/lib/modules/extensions/worker.ts`), define a small `chrome.*`
   subset, implement manifest validation, permissions, storage, and popup windows.
3. **Drop plugin UI on desktop** — keep the extension worker for first-party
   extensions only.

Recommendation: (3) short term; (2) only if third-party extensions are strategic.

## 4. Phased implementation plan

### Phase 0 — Contract guardrails (implemented)

**Goal:** make missing backend methods impossible to ship silently.

Implemented:

1. `.github/workflows/ci.yml` runs frontend `lint`, `gql:check`, `check`, and `build`,
   the bridge-shim test, `cargo fmt --check`, and `cargo test --lib` on every pull
   request. Clippy has since landed as a blocking gate; dependency audits are wired
   but remain non-blocking until the existing advisories are triaged.
2. `warn_once!` (`src-tauri/src/macros.rs`) logs intentionally unsupported commands
   once per call site. User-triggered stubs (`pluginImport`, `unsafeUseInternalALAPI`,
   `updateToNewEndpoint`) now reject with a clear message; startup-safe stubs log once
   and resolve. Casting and Discord RPC are implemented and no longer stubs.
3. `bridge/native-bridge.ts`, the root Vite scaffold (`index.html`, `src/main.js`),
   and the inert vendored `interface/.github/workflows/check.yml` were removed.
   `src-tauri/init-bridge.js` is the only bridge.
4. `Cargo.lock` is committed. Releases now run on `v*` tags (or manual dispatch)
   instead of every `master` push.
5. Unsupported UI is labeled rather than hidden: remote access is functional but has a
   partial CA UX; NZB, plugins, and ANGLE remain labeled. Discord RPC and Chromecast
   playback are implemented; cast controls and DLNA are not.
6. `ROADMAP.md`, `FEATURE_MAP.md`, and `FILES.md` were refreshed against `6.5.65`.

Acceptance: CI fails when a native method is missing; no user-triggered stub resolves
successfully without a log.

### Phase 1 — DNS + CORS foundation (implemented)

**DoH** — `src-tauri/src/net/doh.rs`, `src-tauri/src/net/mod.rs`

- `DohResolver` implements `reqwest::dns::Resolve` using the JSON API
  (`Accept: application/dns-json`), with A/AAAA queries, a TTL cache (30 s–1 h),
  negative caching for NXDOMAIN/NODATA, and system-resolver fallback on transport
  errors.
- Known providers are bootstrapped through a fixed IP (`ClientBuilder::resolve`)
  so DoH works when the system resolver is blocked; the hostname is still used for
  TLS SNI and certificate validation.
- `HttpClients` holds the proxy and updater clients. `set_doh` validates the URL and
  rebuilds both clients; an invalid URL returns an error and leaves the active
  clients unchanged.
- `PublicResolver` filters loopback, private, link-local, CGNAT, multicast, and
  IPv4-mapped private addresses from every Rust-side lookup.
- `proxy.rs` and `check_update` now use the shared clients.
- Tests cover A/AAAA parsing, TTL clamping, negative caching, endpoint validation,
  bootstrap selection, the public-address filter, and a live Cloudflare lookup
  (ignored by default).

**CORS** — `src-tauri/src/net/mod.rs`, `src-tauri/src/proxy.rs`

- `CorsAllowlist` holds up to 32 exact HTTPS hostnames added at runtime.
- `enable_cors` validates scheme, credentials, port, IP literals, `localhost`,
  `.local`, wildcards, and single-label hosts, then logs additions.
- `proxy_fetch` checks the fixed first-party list plus the runtime list; redirects
  are revalidated against both.
- Dynamic hosts may forward `Authorization` (the caller supplies the value); the
  fixed credential scoping for AniList/MAL/SIMKL/Kitsu is unchanged.
- `init-bridge.js::enableCORS` invokes the command and adds returned hosts to its
  `PROXY_HOSTS` map. Extension workers receive the same list through
  `setProxyHosts` so their fetch shim routes new hosts through the relay.

Acceptance met: setting a DoH provider changes Rust-side resolution (verified with a
live Cloudflare lookup); `enableCORS` makes a new host reachable through the proxy
without rebuilding the app (covered by the bridge-shim test and Rust allowlist tests).

### Phase 2 — Torrent correctness (implemented)

**Incoming connections** — `src-tauri/src/net/probe.rs`, `src-tauri/src/net/nat.rs`

- Starts a temporary `mainline` DHT node in server mode on the requested UDP port,
  falling back to an ephemeral port when the torrent session already owns it.
- Resolves DHT bootstrap hosts through the active DoH-aware public resolver.
- Maps TCP and UDP with NAT-PMP and UPnP. A missing automatic mapping does not abort
  the check, because a manually forwarded port can still be reachable.
- Announces a valid 20-byte test infohash (upstream's 39-hex-character value plus a
  trailing zero) and waits 30 s for any public `get_peers` or `announce_peer` request.
- Uses a 2-minute mapping lease instead of explicitly removing the mapping, so a
  probe can never tear down the torrent session's own mapping.
- `mainline` 8 does not re-export its request enum, so the request filter classifies
  the stable `Debug` representation. Only requests from public source addresses are
  treated as evidence.

**Protocol status** — `src-tauri/src/torrent/rqbit.rs`

- `dht`: `session.get_dht().is_some()`.
- `lsd`: true for non-private torrents; librqbit always starts its LSD server.
- `pex`: true for non-private torrents. librqbit has no public PEX switch, so the
  "Disable PeX" setting is currently a no-op. The status reports actual behavior
  instead of mirroring an ineffective setting.
- `nat`: at least one NAT-PMP/UPnP TCP/UDP mapping succeeded for the session port.
  Upstream requires both clients; most routers implement only one protocol, so this
  reports whether automatic forwarding is actually available.
- `forwarding`: a live peer has at least one accepted inbound connection; a bound
  local port alone is not enough.
- `persisting`: `torrent_persist`.
- `streaming`: per-torrent flag set only when a foreground torrent was added in
  deselected mode; cleared on delete, eviction, or background promotion.

**Tracker scrape** — `src-tauri/src/torrent/scrape.rs`

- Implements HTTP(S) scrape (BEP 48) and UDP scrape (BEP 15) with a 5 s budget.
- Uses the tracker URLs librqbit already parsed from `announce`/`announce-list`;
  scraping does not require a second metadata parser.
- Preserves passkeys and other tracker query parameters, strips announce-only fields,
  and reports missing results as `failed: true`.
- Resolves UDP tracker and DHT bootstrap hosts through the shared DoH resolver and
  rejects non-public addresses.
- `updatePeerCounts` queries Nyaa (upstream's only tracker) plus AniRena and NekoBT.
  Nyaa is unreachable on some networks; the fallbacks fill the gap. Hashes that no
  tracker returned are omitted so the extension's own counts survive.
- HTTP and UDP scrapes are covered by local axum/UDP mock tests.

**Streamed downloads**

- Foreground torrents are added with `only_files: Some(vec![])` (deselected) when
  "Streamed Download" is enabled. librqbit's streaming reader selects pieces on
  demand. Background torrents select all files, including when an existing streamed
  torrent is promoted to a background download.

Acceptance met: `trackers` returns per-tracker scrape results with failure flags;
`updatePeerCounts` returns real seeder/leecher/downloaded counts;
`checkIncomingConnections` only returns `true` after an observed DHT request; a
foreground torrent added in streamed mode starts deselected.

### Phase 3 — HTTP webseeds (implemented)

**Source layer**

- Add `src-tauri/src/torrent/source/mod.rs`:
  - `trait FileSource { fn len(&self) -> u64; async fn read_range(&self, start: u64, len: usize) -> Result<Bytes, String>; }`
  - `SourceRegistry` keyed by `(infohash, file_id)`.
  - `SourceReader` implementing `AsyncRead + AsyncSeek`, with a pending future and a
    chunk cache.
- Hook `open_seekable_file_stream`, `read_file_range`, and `open_file_stream`.
- Keep the librqbit stream as the fallback.

**HTTP source**

- Port the behavior of `torrent-client/webseed/http.ts`.
- `src-tauri/src/torrent/source/http.rs`:
  - `Range: bytes=start-end`, optional `Authorization`;
  - validate `Content-Range`, handle `200` (server ignored Range) and `206`;
  - retries (5), `429 Retry-After`, 60 s timeout;
  - token-bucket rate limit from `rateLimit` (requests/minute, like upstream);
  - max chunk size and LRU cache.
- `create_http_webseed`:
  - validate URL (no credentials in URL; http/https only);
  - resolve the target file: single file, explicit `fileIndex`, or basename match;
  - register the source; return a clear error if no file matches.
- Tests: local axum server with Range, auth, 429, and a slow response; play and seek.

Acceptance: a torrent with no peers but a valid HTTP webseed plays and seeks; a bad
URL/auth fails with a clear error.

### Phase 4 — NZB/NNTP (3–5 weeks, decision gate)

Only start if Usenet is in scope. The upstream implementation is
`torrent-client/webseed/nzb.ts` (323 lines) plus `nzb-file`/`nzb-parser`; the Rust port
is a new subsystem, not a translation of one file.

**Modules**

- `src-tauri/src/torrent/source/nzb/parser.rs`
  - parse NZB XML (`quick-xml`), gzip (`.nzb.gz`), file/segment metadata;
  - keep `subject`, `bytes`, `date`, segment `number`/`bytes`.
- `src-tauri/src/torrent/source/nzb/nntp.rs`
  - connection pool (`nzbPoolSize`), TLS (`tokio-rustls`), `AUTHINFO USER/PASS`;
  - `BODY <message-id>`, multiline dot-unstuffing, yEnc decode;
  - per-article timeout, retry/backoff, missing-article handling, rate limiting.
- `src-tauri/src/torrent/source/nzb/mod.rs`
  - map torrent files to NZB files by name/path, then by size;
  - probe segments at 0/25/50/75% to learn segment size and reject reposts;
  - build a segment index; `read_range` computes the covering articles, fetches
    them (upstream uses 6 articles per request), concatenates, and trims.
- `create_nzb`:
  - validate the URL, download `.nzb`/`.nzb.gz`, parse, map, register;
  - surface auth/DNS/article errors through `native://error`.
- Settings: reuse `nzbDomain`, `nzbPort`, `nzbLogin`, `nzbPassword`, `nzbPoolSize`;
  validate before connecting; never log credentials.

**Tests**

- Fixture NZB + a mock NNTP server serving yEnc articles.
- Multi-connection fetch, missing article retry, wrong password, truncated article.
- Play/seek an NZB-only torrent.

**Risks**

- Provider-specific NNTP quirks, article gaps/DMCA, malformed yEnc, connection limits.
- Mapping by size is ambiguous when multiple files share a size; prefer name/path.
- Do not attempt to integrate with librqbit's piece picker; use the source overlay.

Acceptance: an NZB-only torrent plays and seeks; failures are actionable; credentials
never appear in logs.

### Phase 5 — Discord + desktop polish (Discord RPC, accent color, and updater cleanup done)

**Discord RPC**

- Port the behavior of `electron/src/main/discord.ts`.
- Add `src-tauri/src/discord.rs` using `discord-rich-presence` (or `discord-sdk`).
- Client ID from upstream: `954855428355915797`.
- Wire `toggleDiscordDetails`, `setMediaSession`, `setPositionState`,
  `setPlayBackState`; debounce updates (~2 s) like Electron.
- Activity: title, episode/progress, paused/playing, timestamps, large image.
- Reconnect with backoff; do nothing when Discord is absent.
- Keep `setActionHandler` on `navigator.mediaSession`; add native OS media controls
  (`souvlaki`) only if testing shows the webview lacks them on Linux.

**Accent color (implemented)**

- Windows: `HKCU\Software\Microsoft\Windows\DWM\ColorizationColor`.
- macOS: `defaults read -g AppleAccentColor` mapped to system accent hex.
- Linux: `org.freedesktop.portal.Settings` `accent-color` via `zbus`, fallback `#ffffff`.

**Updater decision (implemented)**

Upstream reference: `electron/src/main/updater.ts` + `electron-updater`.

**Chosen: Option B — keep the current "check GitHub, open release page" flow.**
Unused `tauri-plugin-updater` has been removed and the update page button opens the release page.

**Dead / decision methods**

- Remove `transparency`, `setExperimentalGPU`, and `updateToNewEndpoint` from the
  bridge and the `native` type, or return an explicit "unsupported" error. They are
  dead in Electron too.
- `unsafeUseInternalALAPI`: Electron relaunches with `--use-internal-al-api` and
  rewrites `anilist.co/graphql` requests. If the internal API is still required,
  implement it as a proxy route; otherwise remove the setting. Do not leave it as a
  silent no-op.

### Phase 6 — Remote access (4–6 weeks, in scope)

**Status: protocol core + HTTPS + discovery landed.** `src-tauri/src/remote/` now has:

- `crypto.rs`: HKDF-SHA256 + AES-256-GCM matching `remote.ts`/`host/util.ts`, with
  Node-generated known-answer tests.
- `channel.rs` / `dispatch.rs`: per-session channels, SSE payload framing, and the
  abslink `APPLY`/`GET`/`RELEASE` subset with `throw` handler responses.
- `auth.rs`: persisted pairing key (0600) and local-vs-public peer classification.
- `tls.rs`: per-install CA (persisted cert/key) signing a server certificate for
  `hayase.local`, loopback, and LAN addresses; TLS config for the HTTPS listener.
- `server.rs`: axum HTTPS server (`GET /`, `GET /events/{session}`,
  `POST /message/{session}`) with an origin allowlist. The discovery endpoint only
  returns the pairing key to local/private peers.
- `mdns.rs` / `advertise.rs`: `hayase.local` mDNS advertisement and TCP NAT-PMP/UPnP
  mapping with a refresh loop.
- `api.rs`: the torrent backend exposed over the channel with the same method names
  as `interface`'s `TorrentClient` (library, torrent/file/peer/tracker info, add,
  rescan, delete, attachments, tracks, chapters, webseeds/NZB), plus input validation.
- `server.rs` also proxies `/webtorrent/{session}/...` and `/attachments/{session}/...`
  to the local stream server for an open channel.
- `examples/remote_spike.rs` + `tests/remote-spike.mjs`: cross-language TLS harness.
- `host.rs`: app lifecycle (`RemoteHostState::apply`) that starts/stops the HTTPS
  listener and advertiser when `remoteAccess` changes (`off`/`local`/`localAndRemote`),
  wired into app startup and `update_settings`.
- Hardening: per-peer rate limiting, session UUID validation, a 16 MiB message body
  cap, and channel cleanup when the last event stream disconnects.
- Proxied callbacks: client `proxy()` arguments become callable host callbacks, so
  embedded subtitle cues stream over remote access.

Remaining: CA installation UX, error subscriptions and casting callbacks over remote
(they need more proxied callback types), then casting.

Port `torrent-client/host/`:

- HTTP/2 TLS server (`h2`/`axum-server` + `rcgen`) with a per-install CA.
- mDNS advertisement (`mdns-sd`) and NAT-PMP/UPnP mapping (`igd-next`, `natpmp`).
- The `abslink` channel protocol: EventSource + POST + HKDF/AES-GCM, matching
  `interface/src/lib/modules/remote.ts`.
- Expose the torrent API over the channel; local vs `localAndRemote` modes.
- Security: pairing key, origin checks, rate limits, no unauthenticated file access.

This is a large protocol port with TLS-trust and NAT-traversal risk. Confirmed in
scope, but sequence it after the torrent correctness and webseed work. Until it
lands, label the setting as unavailable rather than shipping a toggle that does
nothing.

### Phase 7 — Casting (4–6 weeks, in scope)

- Chromecast: mDNS `_googlecast._tcp`, CASTV2, media metadata/status.
- DLNA: SSDP discovery + SOAP `AVTransport`/`ConnectionManager`.
- `getDisplays` should stream discoveries; `castPlay`/`castClose` manage sessions.
- Use the LAN stream URL, not loopback.

**Status: discovery + CASTV2 transport + session landed.**
`src-tauri/src/cast/` has:

- `chromecast.rs`: mDNS browse of `_googlecast._tcp.local.`, TXT friendly name
  (`fn`/`n`), IPv4-first address, `cast://<address>` hosts, and a shared `Discovery`
  state that emits `native://displays` updates. `cast_discover` starts it once and
  `init-bridge.js` forwards the event to `getDisplays(cb)`.
- `castv2.rs`: `CastMessage` protobuf encode/decode, 4-byte length framing, a TLS
  connection to port 8009 with the device's self-signed certificate accepted (as
  upstream does), and a 1 MiB frame cap.
- `session.rs`: receiver `CONNECT`/`LAUNCH`, transport `CONNECT`, media `LOAD`,
  request-id correlation, automatic `PING`→`PONG`, and `close`. `DEFAULT_MEDIA_RECEIVER`
  is `CC1AD845`.
- Tests: protobuf round-trips, a real TLS echo, and a mock cast device that exercises
  launch + load.

**Interface wiring:** `cast_discover`, `cast_play`, and `cast_close` are registered in
`lib.rs`; `init-bridge.js` forwards discovery events and now also delivers the current
device snapshot to late subscribers. The bridge maps the UI's `media.contentId` to a
`cast_play` URL, so the existing player cast button/session screen reaches the native
backend. The vendored `chromecast.ts` PresentationRequest code remains only as a
browser/Electron fallback; the Tauri bridge overrides it.

**Remaining:** pause/seek/stop/status/volume (CASTV2 media namespace), device-reported
`currentTime`/`duration`/`playerState`, media metadata, audio/subtitle track transport
(or a documented native-rendering decision), DLNA (SSDP + SOAP), and remote-access
cast callbacks.

**Hayase port assessment:** a direct port is not plausible. Hayase’s sender uses the
browser Presentation API (`interface/src/lib/modules/chromecast.ts`) plus Node
`torrent-client/chromecast`/`dlna`; Tauri webviews do not provide
`PresentationRequest`, and Anesa’s backend is Rust. The native CASTV2 slice is the
correct port path. The upstream custom receiver’s `tracks`/`subtitle` messages are
also Chromecast-app-specific, so subtitle transport needs a deliberate receiver
decision.

Keep the cast UI disabled on platforms where discovery does not work, and verify LAN
playback on Windows before advertising casting as complete.

### Phase 8 — Plugins (deferred, after Phase 9, 4–8 weeks)

Deferred until Phase 9 and the remaining M2 work are done. See §3.4. Upstream
reference: `electron/src/main/plugins.ts`. If the decision is "custom runtime":

- Rust: `plugin_list/import/delete/popup` manage a plugins directory, validate
  manifests, extract `.zip`/`.crx` safely (path traversal checks), and open a popup
  window with a restricted origin.
- Frontend: extend `extensions/worker.ts` with the supported `chrome.*` subset,
  permissions, storage, and a fetch bridge.
- Security: no arbitrary `eval`, explicit host permissions, sandboxed popup, signed
  manifests if possible.

If the decision is "no third-party plugins": remove the plugin settings UI on desktop
and keep the existing first-party extension worker.

### Phase 9 — Cleanup and security (next backend priority)

**Status: in progress.** Done: clippy and dependency-review CI gates, bridge contract
test, strict external/player URL validation, download/player path traversal checks,
remote-fetch SSRF guard, infohash validation, and tests for each. The `cargo audit` and
`pnpm audit` jobs are wired but non-blocking until the existing advisories are
triaged.

Remaining:

- Introduce an `AppError` enum with stable codes; map to `native://error` payloads.
- Add a DNS-rebinding check in the actual webseed/NZB fetcher (the literal-IP guard
  exists; hostname resolution checks do not).
- Move auth tokens from `localStorage` to the OS keychain (`keyring` or Stronghold)
  with a one-time migration.
- Add path-traversal and SSRF tests for every command that takes a path or URL.
- Update `documentation/FEATURE_MAP.md`, `FILES.md`, and `DEV_GUIDE.md` when modules
  land.

Phase 8 does not start until these items are closed.

## 5. Priority matrix

| Item | User impact | Effort | Risk | Priority |
|---|---|---|---|---|
| Contract tests / remove stale bridge | Prevent regressions | S | Low | P0 (done) |
| DoH wiring | Fixes a visible setting; unblocks blocked networks | S | Low | P0 (done) |
| Dynamic CORS | Extensions/third-party APIs work | S–M | Medium (SSRF) | P0 (done) |
| Protocol status + incoming test + tracker scrape | Correct UI/network diagnostics | M | Medium | P1 (done) |
| HTTP webseeds | Hybrid/DDL playback | M | Medium | P1 (done) |
| Discord RPC | Visible desktop integration | M | Low | P1 (done) |
| Accent color / updater decision | Polish / trust | S–M | Low | P1 (done) |
| NZB/NNTP | Usenet playback | XL | High | P2 (scope decision) |
| Remote access | Mobile/TV playback | XL | High | P2 (core landed; finish UX/callbacks) |
| Casting | TV playback | XL | High | P2 (Chromecast core landed; finish controls/metadata/DLNA) |
| Phase 9 cleanup/security | Trust, maintainability | M | Medium | P1 (next) |
| Plugins (Phase 8) | Extension ecosystem | XL | High | P3 (deferred until Phase 9/M2) |

## 6. Next sprint (after Phase 0)

1. **Webseed spike** — validate the `SourceReader` overlay against a local HTTP range
   server before committing to the Phase 3 estimate.
2. **Phase 3 implementation** — HTTP source, Range validation, retries/rate limits,
   `rqbit.rs` integration, and play/seek acceptance tests.
3. **Parallel visible win** — Discord Rich Presence (Phase 5) or volume boost.

Deliverable: a peerless torrent with a valid webseed plays and seeks; bad URLs/auth
fail clearly.

## 7. Decisions

1. **Usenet/NZB**: deferred until Phase 3 is complete. Until then the NZB settings are
   labeled unsupported and the native call fails clearly.
2. **Rebrand**: dedicated PR immediately after Phase 0, before Phase 3. `hayase://` is
   tied to OAuth redirect URIs and protocol registration, so it needs a compatibility
   alias and provider-side coordination.
3. **Shiru parity**: start with the small wins (Discord RPC, volume boost, per-series
   subtitle memory) and run a provider-neutral dub/sub + notification design spike in
   parallel.
4. **Windows media controls**: verify whether the WebView2 `navigator.mediaSession`
   integration is sufficient before adding `souvlaki`.
5. **Tauri updater dependency**: remove `tauri-plugin-updater` now that "open the
   release page" is chosen, or leave it for a future signed-updater implementation?
6. **Remote access**: the host runs in-app under `remoteAccess`, and the vendored UI
   selector is enabled (a carried `interface/` patch). Clients must trust the
   per-install CA once; the host only hands the pairing key to local/private peers.
7. **Internal AniList API**: the Electron app rewrites GraphQL requests to
   `anilist.co/graphql/` and injects the webview session cookie plus `x-csrf-token`.
   Tauri does not expose the webview cookie jar the same way, so the setting was
   removed from the UI in `chore/contract-cleanup`; `unsafeUseInternalALAPI` stays as
   an explicit rejecting stub in `init-bridge.js`. Revisit only if cookie/CSRF access
   becomes available or a validated proxy route is designed.
8. **Casting**: Chromecast remains in scope (Phase 7). A direct Hayase port is not
   plausible because the UI sender uses the browser Presentation API and the backend
   lives in Node `torrent-client`; continue the native Rust CASTV2 implementation,
   then decide on DLNA. Do not remove casting-related contract entries as "dead".
9. **Phase ordering (2026-12-06)**: Phase 9 cleanup/security is prioritized before
   Phase 8 plugins. Remaining M2 dub/sub and notification work sits between them.
