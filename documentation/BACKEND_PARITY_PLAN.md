# Backend parity plan: Tauri/Rust vs Electron

> Status: proposal · 2026-12-02
>
> Frontend reference: `hayase-app/interface@c2c6a54b` (v6.5.65)
> Backend reference: `hayase-app/electron@9bdd15b` + `hayase-app/torrent-client@f6d0e38`
> Anesa backend: `src-tauri/` (Tauri 2, librqbit 9.1)
>
> This plan covers the native/backend work needed to match the Electron app. It is
> deliberately implementation-oriented: each phase lists the files to add or change,
> the upstream code to port, and the acceptance checks.
>
> Frontend status: the missing upstream navigation fix (`c2c6a54b`) is ported on
> `fix/navigation-in-forms`; the backend plan is independent of that PR.

## 0. TL;DR

The `window.native` contract is **complete on paper**: all 72 methods in
`native/index.ts` are exposed by `src-tauri/init-bridge.js`. The problem is what
happens behind them.

- **2 methods hard-fail**: `createNZB`, `createHTTPWebSeed`.
- **~15 methods are no-ops**: CORS, Discord, casting, plugins, GPU/transparency,
  endpoint switching, debug/profile.
- **~10 methods are partial**: DoH is persisted but never used, protocol status and
  tracker stats are placeholders, incoming-connection checks are a heuristic,
  accent color is hard-coded, and media-session calls only reach the browser API.
- **Two features have no backend at all**: remote access (`ClientSettings.remoteAccess`
  is only stored) and the Chrome-extension/plugin host.

Recommended order:

1. **DoH + dynamic CORS + contract tests** (small, high leverage).
2. **Torrent correctness**: protocol status, tracker scrape, incoming-connection test.
3. **HTTP webseeds** (overlay reader), then **NZB/NNTP** if Usenet is in scope.
4. **Discord RPC + desktop polish** (accent color, updater decision).
5. **Remote access / casting / plugins** only after an explicit scope decision; these
   are multi-week ports and are better hidden than half-shipped.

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
contract entries; remove them from the bridge rather than porting them.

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
| `checkIncomingConnections` | PARTIAL | `rqbit.rs` only checks whether the session is listening or the port is free. Electron maps a port via UPnP/NAT-PMP and does a DHT announce round-trip. |
| `protocolStatus` | PARTIAL | DHT/persisting/streaming are real; `lsd` is a guess, and `nat`/`forwarding` are derived from `listen_addr`. PEX is correct (`torrent_pex == true` means disabled). |
| `trackers` | PARTIAL | Returns tracker URLs with zeroed stats; no announce-list parsing or scrape. |
| `updatePeerCounts` | PARTIAL | Uses live peer counts; `downloaded` is always `"0"` and there is no tracker scrape. |
| `createNZB` | FAIL | Returns "NZB webseed support is not implemented". |
| `createHTTPWebSeed` | FAIL | Returns "HTTP webseed support is not implemented". |
| `downloadProgress` / `updateProgress` | OK | Emits Tauri events. |
| `debug`, `profile` | STUB | Intentionally empty; low priority. |

### 2.2 Networking / settings

| Method | Status | Gap |
|---|---|---|
| `setDOH` | PARTIAL | Writes `settings.doh`; `commands.rs` says "DoH resolution is not wired yet". No Rust client uses it. |
| `enableCORS` | STUB | No-op. The proxy allowlist is a hard-coded `ALLOWED_PROXY_HOSTS`. |
| `unsafeUseInternalALAPI` | STUB | No-op. Electron relaunches with `--use-internal-al-api` and rewrites AniList requests. |
| `updateToNewEndpoint` | STUB | Dead contract entry (not in Electron preload). Remove. |
| `setExperimentalGPU` | STUB | Dead contract entry. Remove. |
| `transparency` / `defaultTransparency` | STUB | `defaultTransparency` returns `false`; `transparency` is a no-op. Dead in Electron preload. Remove or implement window transparency. |
| `accentColor` | PARTIAL | Returns `#ffffff`; Electron reads `systemPreferences.getAccentColor()`. |
| `checkUpdate`, `updateReady`, `updateAndRestart` | PARTIAL | GitHub release check only; `updateAndRestart` opens the release page. The Tauri updater plugin is configured but inactive. |

### 2.3 Desktop / integrations

| Method | Status | Gap |
|---|---|---|
| `toggleDiscordDetails` | STUB | No Discord RPC module. |
| `setMediaSession`, `setPositionState`, `setPlayBackState`, `setActionHandler` | PARTIAL | Browser `navigator.mediaSession` only. Electron forwards the same state to Discord. OS media controls may work through the webview; verify per platform. |
| `getDisplays`, `castPlay`, `castClose` | STUB | No Chromecast/DLNA backend; `getDisplays` returns `[]`. |
| `pluginList`, `pluginImport`, `pluginDelete`, `pluginPopup` | STUB | No extension host. `pluginList` returns `[]`, import rejects, delete/popup no-op. |
| `authAL`, `authMAL` | OK (active bridge) | Implemented via `hayase://authorize` deep links in `init-bridge.js`. The old `bridge/native-bridge.ts` still throws; it is not the active bridge. |
| `share` | OK | `navigator.share` fallback. |
| `navigate`, `errors`, `getLogs`, `getDeviceInfo`, `openUIDevtools`, `openTorrentDevtools` | OK | |
| `version`, window controls, `selectPlayer`, `selectDownload`, `spawnPlayer`, `setZoom`, `setHideToTray`, `setAngle`, `restart` | OK | |

### 2.4 Settings with no implementation

| Setting | Current behavior |
|---|---|
| `remoteAccess` (`off` / `local` / `localAndRemote`) | Stored in `ClientSettings`; no host server, mDNS, TLS, or NAT mapping. |
| `nzbDomain`, `nzbPort`, `nzbLogin`, `nzbPassword`, `nzbPoolSize` | Stored and shown in the UI; `createNZB` fails. |
| `doh` | Stored; not applied. |

## 3. Architecture decisions

### 3.1 DoH belongs in Rust HTTP clients, not the webview

Implement a `reqwest::dns::Resolve` backed by a DoH JSON resolver and install it on
every Rust `reqwest::Client` that talks to the network:

- `src-tauri/src/proxy.rs` (metadata/API proxy)
- `commands.rs::check_update`
- future HTTP webseed and NZB fetch code
- subtitle/metadata HTTP calls, if any

Use the provider's IP as the bootstrap endpoint (`https://1.1.1.1/dns-query`) to avoid
a resolver loop. Cache answers by TTL. On DoH failure, fall back to the system
resolver and log once. Document that direct `fetch()` calls from the webview still use
the OS resolver; anything that must honour DoH should go through `proxy_fetch`.

Electron's `onErrorOccurred` fallback (`ERR_NAME_NOT_RESOLVED` → switch to
`https://1.1.1.1/dns-query` and reload) is mostly irrelevant because Anesa serves the
UI from local assets. Implement the equivalent retry for proxy requests instead.

### 3.2 CORS: dynamic proxy allowlist, not header rewriting

`enableCORS(urls)` should add exact hosts to a runtime allowlist used by
`proxy_fetch`. The bridge should also add those hosts to its `PROXY_HOSTS` map so the
frontend routes the request through Rust in the first place.

Security rules:

- `https:` only (allow `http://localhost` only if a plugin explicitly needs it).
- Exact host, no wildcards, no userinfo, no path-based trust.
- Cap the list (e.g. 32 hosts) and log additions.
- Reject loopback/private IP literals by default; the proxy already has SSRF checks.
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

### Phase 0 — Contract guardrails (2–3 days)

**Goal:** make missing backend methods impossible to ship silently.

Tasks:

1. Keep `documentation/BACKEND_PARITY_PLAN.md` (this file) current.
2. Add `scripts/check-native-contract.mjs`:
   - parse method names from `native/index.ts`;
   - parse keys from `src-tauri/init-bridge.js`;
   - fail if a native method is missing, or if a stub is added without an entry in
     the parity table.
3. Add CI gates: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`,
   frontend `pnpm check`, and the contract check.
4. Add a `warn_once!` helper for intentionally unsupported methods. Startup-safe
   methods (`enableCORS`, `transparency`, `setExperimentalGPU`) may stay silent;
   user-triggered ones (`pluginImport`, `castPlay`, `createNZB`) should return a
   clear error, not a resolved promise.
5. Delete `bridge/native-bridge.ts` or replace it with a comment pointing at
   `src-tauri/init-bridge.js`. It is stale, throws on auth, and is easy to wire by
   mistake.

Acceptance: CI fails when a native method is missing; no user-triggered stub resolves
successfully without a log.

### Phase 1 — DNS + CORS foundation (1 week)

**DoH**

- Port the behavior of `torrent-client/network/doh.ts` (provider list, A/AAAA, TTL,
  fallback); the Electron-side failure handling is in `electron/src/main/app.ts`.
- Add `src-tauri/src/net/mod.rs` and `src-tauri/src/net/doh.rs`.
- Implement `DohResolver`:
  - JSON API (`Accept: application/dns-json`), A/AAAA queries;
  - bootstrap via provider IP, 5 s timeout, TTL cache, negative cache;
  - fallback to the system resolver on error;
  - implement `reqwest::dns::Resolve`.
- Add a `HttpClients` state (proxy, updater, aux) built with the current resolver.
- Change `set_doh` to rebuild the clients. It can stay synchronous if the rebuild is
  cheap; otherwise make the command `async`.
- Wire `proxy.rs`, `check_update`, and future source modules.
- Add a test with a local mock DoH server; assert A/AAAA parsing, TTL expiry, and
  fallback.

**CORS**

- Add `ProxyState` with `static_hosts` and `dynamic_hosts: RwLock<HashSet<String>>`.
- Add `enable_cors(urls: Vec<String>)` command with validation.
- Make `proxy_fetch` check both sets.
- Update `init-bridge.js::enableCORS` to invoke the command and add hosts to
  `PROXY_HOSTS`.
- Tests: allowed host, denied host, non-HTTPS rejection, credentials rejection,
  private-IP rejection, list cap.

Acceptance: setting a DoH provider changes proxy resolution; `enableCORS` makes a new
host reachable through the proxy without rebuilding the app.

### Phase 2 — Torrent correctness (1–2 weeks)

**Incoming connections**

Port the Electron logic:

1. Bind a temporary TCP listener on the requested port (or `0`).
2. Map it with NAT-PMP/UPnP (`igd-next` + `natpmp`).
3. Announce a test infohash on the DHT and wait up to 30 s for `announce_peer` or
   `get_peers`.
4. Return `true` only when a round-trip is observed; clean up the mapping/listener.

If a full DHT round-trip is too invasive, return `false` with a reason and label the
setting "unknown" in the UI rather than returning a misleading `true`.

**Protocol status**

- `dht`: `session.get_dht().is_some()`.
- `pex`: keep the existing semantics (`torrent_pex == true` means disabled) and add a
  private-torrent check.
- `lsd`: librqbit does not expose it; return `false` until a real LSD implementation
  exists, or add a feature flag.
- `nat` / `forwarding`: track the UPnP/NAT-PMP mapping state from the incoming test
  and session startup.
- `persisting` / `streaming`: from settings.

**Tracker scrape**

- Parse `announce`/`announce-list` from `torrent_bytes` with a bencode crate.
- Query HTTP and UDP trackers for `complete`/`downloaded`/`incomplete`; honour
  timeouts and failures.
- Feed `trackers` and `updatePeerCounts`.
- Tests with a local HTTP tracker and a UDP tracker mock.

Acceptance: the UI shows real tracker stats; `checkIncomingConnections` does not
return `true` for a merely bound port.

### Phase 3 — HTTP webseeds (1–2 weeks)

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

### Phase 5 — Discord + desktop polish (1–2 weeks)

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

**Accent color**

- Windows: `HKCU\Software\Microsoft\Windows\DWM\ColorizationColor`.
- macOS: `NSColor.controlAccentColor` via `objc2-app-kit`.
- Linux: `org.freedesktop.portal.Settings` `accent-color` (ashpd), fallback `#ffffff`.
- Cache and refresh on theme change if feasible.

**Updater decision**

Upstream reference: `electron/src/main/updater.ts` + `electron-updater`.

- Option A: enable `tauri-plugin-updater` with a signing key and GitHub releases.
  Requires release pipeline changes and a public key in `tauri.conf.json`.
- Option B: keep the current "check GitHub, open release page" flow and remove the
  in-app download/restart UI.
- Do not leave `updateReady`/`updateAndRestart` looking like a real updater if it only
  opens a browser.

**Dead / decision methods**

- Remove `transparency`, `setExperimentalGPU`, and `updateToNewEndpoint` from the
  bridge and the `native` type, or return an explicit "unsupported" error. They are
  dead in Electron too.
- `unsafeUseInternalALAPI`: Electron relaunches with `--use-internal-al-api` and
  rewrites `anilist.co/graphql` requests. If the internal API is still required,
  implement it as a proxy route; otherwise remove the setting. Do not leave it as a
  silent no-op.

### Phase 6 — Remote access (4–6 weeks, defer)

Port `torrent-client/host/`:

- HTTP/2 TLS server (`h2`/`axum-server` + `rcgen`) with a per-install CA.
- mDNS advertisement (`mdns-sd`) and NAT-PMP/UPnP mapping (`igd-next`, `natpmp`).
- The `abslink` channel protocol: EventSource + POST + HKDF/AES-GCM, matching
  `interface/src/lib/modules/remote.ts`.
- Expose the torrent API over the channel; local vs `localAndRemote` modes.
- Security: pairing key, origin checks, rate limits, no unauthenticated file access.

This is a large protocol port with TLS-trust and NAT-traversal risk. Recommendation:
hide the remote-access UI until it is implemented; do not ship a toggle that does
nothing.

### Phase 7 — Casting (4–6 weeks, defer)

- Chromecast: mDNS `_googlecast._tcp`, CASTV2, media metadata/status.
- DLNA: SSDP discovery + SOAP `AVTransport`/`ConnectionManager`.
- `getDisplays` should stream discoveries; `castPlay`/`castClose` manage sessions.
- Use the LAN stream URL, not loopback.

Recommendation: defer and hide the cast UI. The upstream implementation is
`torrent-client/chromecast/` and `torrent-client/dlna/`; both are substantial and
platform-sensitive.

### Phase 8 — Plugins (decision, 4–8 weeks)

See §3.4. Upstream reference: `electron/src/main/plugins.ts`. If the decision is
"custom runtime":

- Rust: `plugin_list/import/delete/popup` manage a plugins directory, validate
  manifests, extract `.zip`/`.crx` safely (path traversal checks), and open a popup
  window with a restricted origin.
- Frontend: extend `extensions/worker.ts` with the supported `chrome.*` subset,
  permissions, storage, and a fetch bridge.
- Security: no arbitrary `eval`, explicit host permissions, sandboxed popup, signed
  manifests if possible.

If the decision is "no third-party plugins": remove the plugin settings UI on desktop
and keep the existing first-party extension worker.

### Phase 9 — Cleanup and security (ongoing)

- Introduce an `AppError` enum with stable codes; map to `native://error` payloads.
- Add path-traversal and SSRF tests for every command that takes a path or URL.
- Move auth tokens from `localStorage` to the OS keychain (`keyring` or Stronghold).
- Add `cargo audit` / `pnpm audit` to CI.
- Update `documentation/FEATURE_MAP.md`, `FILES.md`, and `DEV_GUIDE.md` when modules
  land.

## 5. Priority matrix

| Item | User impact | Effort | Risk | Priority |
|---|---|---|---|---|
| Contract tests / remove stale bridge | Prevent regressions | S | Low | P0 |
| DoH wiring | Fixes a visible setting; unblocks blocked networks | S | Low | P0 |
| Dynamic CORS | Extensions/third-party APIs work | S–M | Medium (SSRF) | P0 |
| Protocol status + incoming test + tracker scrape | Correct UI/network diagnostics | M | Medium | P1 |
| HTTP webseeds | Hybrid/DDL playback | M | Medium | P1 |
| Discord RPC | Visible desktop integration | M | Low | P1 |
| Accent color / updater decision | Polish / trust | S–M | Low | P1 |
| NZB/NNTP | Usenet playback | XL | High | P2 (scope decision) |
| Remote access | Mobile/TV playback | XL | High | P2 (defer) |
| Casting | TV playback | XL | High | P3 (defer) |
| Plugins | Extension ecosystem | XL | High | P3 (scope decision) |

## 6. Recommended first sprint (5 days)

1. **Day 1** — Add the contract check, CI gates, and the parity table; delete the
   stale `bridge/native-bridge.ts` or mark it non-active.
2. **Day 2–3** — Implement `DohResolver` + `HttpClients`; wire `proxy.rs` and
   `check_update`; test with a mock DoH server.
3. **Day 4** — Implement `enableCORS` + dynamic proxy allowlist; test allow/deny and
   SSRF cases.
4. **Day 5** — Fix `protocolStatus` (honest LSD/NAT, private-torrent PEX) and replace
   the incoming-connection heuristic with a real probe or an explicit "unknown"; spike
   the `SourceReader` overlay against a local HTTP range server.

Deliverable: a backend that honestly reports what it supports, honours DoH and CORS,
and has a tested path for the first webseed implementation.

## 7. Open decisions

1. **Usenet/NZB**: is it a target feature, or should the NZB UI be hidden? This
   determines whether Phase 4 happens.
2. **Remote access / casting**: implement, or hide the UI for now? Both are multi-week
   ports with platform risk.
3. **Plugins**: Chrome-extension compatibility (not portable), custom runtime, or
   first-party extensions only?
4. **Updater**: signed in-app updates or "open the release page"?
5. **Platform priority**: Windows-only vs macOS/Linux parity affects accent color,
   media controls, transparency, and plugin strategy.
6. **DoH scope**: confirm that "Rust HTTP clients only" is acceptable; the webview's
   own network stack cannot be reconfigured.
