# Implementation plan — next moves

> Companion to [`../NEXT_MOVES.md`](../NEXT_MOVES.md). Updated 2026-12-06 against
> PR #37 (`fix/issue-36-tailwind-v4-ui`) and `master` (`970250e`). Estimates are
> engineering time, not calendar time.
>
> Sources: `ROADMAP.md`, `BACKEND_PARITY_PLAN.md`, `CI_IMPROVEMENTS.md`,
> `DEV_GUIDE.md`, the vendored `interface/`, and the current GitHub Actions state.

## 0. Constraints

- Static/frontend verification is available in this environment: Node `22.23.5` and
  pnpm live under `/tmp/node-v22.23.5-linux-x64/bin`, so prefix commands with
  `PATH=/tmp/node-v22.23.5-linux-x64/bin:$PATH`. Rust/cargo and a GUI/browser are not
  available; Rust changes are verified by CI, and visual/runtime claims stay
  qualified.
- The `native` TypeScript contract is an external dependency
  (`interface/package.json` → `github:hayase-app/native#e406ed9`), not a vendored file.
  `src-tauri/tests/bridge-shim.mjs` reads `interface/node_modules/native/index.ts` and
  requires every contract method to exist. Removing a method therefore requires a
  fork/vendor of `native`, not just a bridge edit. Adding bridge methods is safe.
- Windows is the priority platform; macOS and Linux must stay buildable.
- Each numbered move maps to one or more PRs. Keep release/versioning, CI, and feature
  work separate so a red CI job is easy to bisect.

## 1. Release pipeline and versioning

**Branch:** `fix/release-artifacts-and-versioning` · **Size:** S (0.5–1 day) · **Done**

**Status (2026-12-06): `v6.5.68` is published.** The GitHub release lists `.deb`,
AppImage, `.rpm`, NSIS `.exe`, `.msi`, `.dmg`, and `.app.tar.gz` assets for all matrix
jobs. `version:check` is wired; the release workflow gates on CI. Keep the checklist
below for the next version.

### 1.1 Produce macOS bundles

`src-tauri/tauri.conf.json` currently sets:

```json
"bundle": { "targets": ["deb", "appimage", "nsis"] }
```

That is why both macOS matrix jobs ended with `No artifacts were found`. The
`v6.5.62` draft release proves `"all"` produced `.dmg`, `.app.tar.gz`, `.msi`, `.rpm`,
`.deb`, and AppImage assets.

Changes:

1. Set `"targets": "all"` in `src-tauri/tauri.conf.json`.
2. Confirm `bundle.icon` contains `icons/icon.icns` for macOS and `icons/icon.ico`
   for Windows (they are already listed).
3. Keep `releaseDraft: true` until every matrix job has uploaded its assets.

### 1.2 Make the app version single-source

The app version is duplicated in root `package.json`, `src-tauri/Cargo.toml`, and
`src-tauri/tauri.conf.json`; all three are now `6.5.68`, matching
`interface/package.json`.

1. Treat `src-tauri/tauri.conf.json` as the source of truth for the **app/release**
   version; keep `interface/package.json` as the **upstream interface** version.
2. Keep the three app files aligned at `6.5.68` now, then bump once per release.
3. Add `scripts/version.mjs`:
   - `node scripts/version.mjs --check` fails if the three app versions differ.
   - `node scripts/version.mjs --set 6.5.69` updates all three and rewrites the
     `hayase-tauri` entry in `src-tauri/Cargo.lock` (or instructs the caller to run
     `cargo check` and commit the lockfile).
4. Add root scripts `version:check` and `version:set`; run `version:check` in CI.
5. Document the release checklist in `DEV_GUIDE.md`: bump → test → tag → verify draft
   assets → publish.

### 1.3 Gate release on CI

1. Add `workflow_call` to `.github/workflows/ci.yml` (keep `pull_request`, `push`,
   `workflow_dispatch`).
2. In `release.yml`, add a `verify` job:

   ```yaml
   jobs:
     verify:
       uses: ./.github/workflows/ci.yml
     publish-tauri:
       needs: verify
   ```

3. Pin `node-version: 22.23.5` in `release.yml` instead of `lts/*` (matches CI).
4. Add a preflight step that checks the tag (`v*`) equals `v` + `tauri.conf.json`
   version when triggered by a tag.
5. Upload each bundle with `actions/upload-artifact` for debugging, in addition to
   letting `tauri-action` attach assets to the draft release.
6. Keep `fail-fast: false` so one platform failure does not hide the others.

### 1.4 Verification

Manual dispatch on `master` must produce one draft release with assets from all four
matrix jobs:

- Linux: `.deb`, AppImage, `.rpm`
- Windows: NSIS `.exe`, `.msi`
- macOS x86_64 and aarch64: `.dmg`, `.app.tar.gz`

Publish `v6.5.68` only after a Windows smoke test. **`v6.5.68` is now published** with
the full asset matrix; keep the Windows smoke-test gate for the next release. macOS
builds are unsigned for now; Gatekeeper warnings are expected. Add
signing/notarization secrets as a later move.

**Acceptance:** one manual dispatch yields a complete draft release; `version:check`
passes; a tag-triggered run creates a release whose tag matches the app version.

## 2. CI, supply chain, and tests

**Status (2026-12-06): done.** Clippy, dependency review, the `cross-spawn` override,
and Vitest are wired; dependency audits are wired but still non-blocking. The cleanup
branches were merged and deleted. Remaining test expansion is tracked under
M2/casting.

**Historical branches:** `chore/clippy-cleanup`, `chore/ci-hardening`, `chore/vitest` ·
**Size:** S/M (2–4 days)

### 2.1 Clean the 11 dead-code warnings

Start from the warning list in the last release log. Delete dead code unless a caller
is clearly intended; do not paper over with blanket `#[allow(dead_code)]`.

| Warning | Location | Likely action |
|---|---|---|
| `playback_rate` never read | `src-tauri/src/discord.rs:41` | Remove the field/argument; Discord activity has no playback-rate field |
| `EVENT_DOWNLOAD_PROGRESS` | `src-tauri/src/events.rs:8` | Check frontend listeners; delete or emit from the download loop |
| `EVENT_TORRENT_ERROR` | `src-tauri/src/events.rs:9` | Check frontend listeners; delete or emit from error paths |
| `record_crash`, `clear_crashes` | `src-tauri/src/settings.rs:94,103` | Delete if crash reporting is not planned; otherwise wire a command |
| `contains`, `update_progress` | `src-tauri/src/torrent/library.rs:92,108` | Delete; `upsert`/`update_rescan_state` cover the callers |
| `file_disk_path` trait method | `src-tauri/src/torrent/mod.rs:387` | Remove from trait, `rqbit.rs` impl, and stub if no caller |
| `looks_like_matroska` | `src-tauri/src/torrent/rqbit.rs:137` | Move under `#[cfg(test)]`; it is only used by tests |
| stream accessors | `src-tauri/src/torrent/rqbit.rs:208` and related | Remove unused public wrappers; keep the fields used by the server |
| `store_attachments`, `read_file_range` | `src-tauri/src/torrent/rqbit.rs:229,709` | Confirm no trait/stream caller; remove or route through the trait |
| `FileSource::len`, `SourceReader::len` | `src-tauri/src/torrent/source/mod.rs:42,91` | Use for length/Content-Length, or delete if the stream API does not need it |
| `sender`, `subscribe`, `reset` | `src-tauri/src/torrent/subtitles.rs:70,99,217` | Delete unused APIs; keep `subscribe_cues` |

#### 2.1.1 Outcome and re-introduction map (PR #14)

PR #14 removed only APIs with no caller in the current tree. Features that may need a
seam later re-add it in their own PR instead of carrying dead code:

| Removed | Re-add when | Current replacement |
|---|---|---|
| `MediaPositionState.playback_rate` | Never | Discord activity only uses position/duration |
| `EVENT_DOWNLOAD_PROGRESS` | The updater emits incremental download progress | `native://update-progress` covers updater state |
| `EVENT_TORRENT_ERROR` | A consumer must distinguish torrent errors | `native://error` with a `source` field |
| `record_crash`, `clear_crashes`, `crash_timestamps` | Renderer crash-loop protection is designed | None; not implemented |
| `LibraryStore::contains`, `update_progress` | Never | `get`, `upsert`, `update_rescan_state` |
| `TorrentBackend::file_disk_path` | Remote access needs on-disk paths | Re-add with the caller |
| `stream_port` / `stream_token` accessors | Remote access needs them | Fields remain and are used by the stream server |
| `store_attachments` | Never | `ensure_media_meta` stores attachments |
| `resolve_file_disk_path`, `read_file_range` | Remote access or NZB has a caller | `open_seekable_file_stream` |
| `FileSource::len`, `SourceRegistry::len`, `SourceReader::len` | NZB needs a length without metadata | `SourceReader::new(source, len)` receives it from `file_meta` |
| `SubtitleTapRegistry::sender`/`subscribe`, tap history | A raw-tap consumer appears | `subscribe_cues` keeps cue history |
| `SubtitleExtractor::reset` | The extractor becomes resumable across seek gaps | Re-sync logic stays in `push` |

Decisions:

- **Error events**: `torrent://error` was never emitted, and the bridge forwards
  `native://error` to the same handler. Deletion was chosen over adding a second error
  channel; add a dedicated event only if a consumer needs the distinction.
- **Crash recording**: Electron persisted renderer crash timestamps for crash-loop
  protection. Tauri has no equivalent wiring, so the field and helpers were removed
  rather than left unused. Revisit as part of a real crash-handling design.
- **NZB**: Phase 4 needs `FileSource::read_range`; the source overlay and registry
  remain. Article indexing supplies lengths, so a source-level `len` is not required.
- **Remote access**: `TorrentBackend::attachments`, `get_attachment`, and the stream
  fields remain; only unused accessors and path helpers were removed.
- **Casting**: no casting-related APIs were removed; Phase 7 (Chromecast) stays in
  scope.

Then add a clippy step:

```yaml
- name: Clippy
  working-directory: src-tauri
  run: cargo clippy --all-targets -- -D warnings
```

Add `components: clippy` to `dtolnay/rust-toolchain`.

### 2.2 Add audit and dependency jobs

1. `cargo audit`: use `rustsec/audit-check@v2` in `ci.yml` (or cache a
   `cargo install cargo-audit` binary). Start non-blocking, then make it required
   after triage.
2. `pnpm audit --audit-level high` in `interface/`; start non-blocking until the
   existing advisories are fixed.
3. Add `.github/dependabot.yml`:
   - `cargo` in `/src-tauri`, weekly
   - `npm` in `/interface`, weekly, grouped minor/patch
   - `npm` in `/`, weekly
   - `github-actions` in `/`, weekly
4. Add `.github/workflows/dependency-review.yml` for pull requests
   (`actions/dependency-review-action`).
5. Pin third-party actions to SHAs after the first green run; keep Dependabot updating
   them.

### 2.3 Fix `cross-spawn`

Dependabot cannot resolve a fix because the lockfile pins `cross-spawn@7.0.6` and the
advisory wants `>=7.1.1`; `7.1.2` is published.

1. Move the existing top-level `overrides` in `interface/package.json` to the
   pnpm-supported location (`"pnpm": { "overrides": { ... } }`) and add
   `"cross-spawn": ">=7.1.2"` (keep `streamx`).
2. Run `pnpm install` and commit the regenerated `interface/pnpm-lock.yaml`.
3. Confirm with `pnpm why cross-spawn` that only `7.1.2` remains, then run the full
   interface checks.
4. If the override is rejected by the current pnpm version, bump the parent that pins
   `cross-spawn` (currently ESLint) instead.

### 2.4 First Vitest suite

1. Add `vitest` and `jsdom` as `interface` devDependencies. Add a `test:unit` script
   (`vitest run`) and a CI step.
2. Add test config either as a `test` block in `vite.config.ts` or a
   `vitest.config.ts` that merges it. Reuse the existing `#lib` alias; add
   `environment: 'jsdom'` for DOM tests.
3. First tests, chosen for low coupling:
   - `src/lib/modules/images.test.ts`: `isAniListImage` host/protocol rules;
     `resolveImage` caches, deduplicates concurrent requests, revokes evicted blob
     URLs. Mock `./native`, `fetch`, and `URL.createObjectURL`.
   - `src/lib/modules/watchProgress.test.ts`: set/get/derive episode progress and
     percentage; jsdom provides `localStorage`.
   - A settings-defaults merge test once the `persisted` store is mocked.
4. Keep `src-tauri/tests/bridge-shim.mjs` as the contract test; do not duplicate it in
   Vitest.

**Acceptance:** CI runs frontend tests, clippy, both audits, and dependency review;
Dependabot PRs can update dependencies; `cross-spawn` is no longer vulnerable.

## 3. Native contract cleanup and the internal-AniList decision

**Status (2026-12-06): done.** Option A landed (dead UI removed, legacy contract
entries remain explicit rejecting stubs); `chore/contract-cleanup` was merged and
deleted.

**Historical branch:** `chore/contract-cleanup` · **Size:** S (0.5–1 day)

Because `native` is an external pinned tarball, removing methods is not a local edit.
Choose one option and record it in `BACKEND_PARITY_PLAN.md` §7:

| Option | Work | Recommendation |
|---|---|---|
| A. Keep legacy stubs, remove dead UI | Remove the internal-API button/call; document the stubs | **Do now** |
| B. Vendor `native` into `interface/packages/native` | Copy tarball, switch dependency, delete methods, update shim | Only if contract churn continues |
| C. Implement internal AniList API | Proxy rewrite + webview cookie/CSRF access | Only if users need it |

Option A steps:

1. Remove the “Use Internal AniList API” `SettingCard` and `useInternalALAPI()`
   function from `interface/src/routes/app/settings/app/+page.svelte`.
2. Keep `unsafeUseInternalALAPI` in `init-bridge.js` as an explicit rejecting stub so
   the pinned `Native` contract still passes the bridge-shim test.
3. Add a short comment in `init-bridge.js` listing `transparency`,
   `setExperimentalGPU`, `updateToNewEndpoint`, and `unsafeUseInternalALAPI` as legacy
   contract entries with no desktop implementation.
4. Add a “carried interface patches” note to `DEV_GUIDE.md` so the removal survives
   future upstream syncs.
5. Leave `transparency`, `setExperimentalGPU`, and `updateToNewEndpoint` as logged
   stubs; they are dead in Electron too.

If C is ever needed: the Electron implementation redirects
`graphql.anilist.co` → `anilist.co/graphql/`, strips `Authorization`, and attaches
`Cookie` + `x-csrf-token` from the webview session (`electron/src/main/al.ts`). Tauri
would need cross-platform webview cookie access and a proxy rewrite; treat it as its
own spike, not part of this cleanup.

**Acceptance:** no user-facing dead action remains, bridge-shim passes, and the
decision is documented.

## 4. Dub/sub tracking and notifications design spike

**Status (2026-12-06): design done; first implementation slice shipped.** The design
lives in `documentation/DUB_SUB_NOTIFICATIONS.md`; the sub-only in-app notification
center is on PR #37. Dub/sub progress and OS notifications remain.

**Historical branch:** `docs/dub-sub-notifications` · **Size:** M (1–2 weeks
design/prototype)

Deliverable: `documentation/DUB_SUB_NOTIFICATIONS.md` with the schema, data-source
decision, conflict policy, notification model, and an implementation breakdown. The
original design move was documentation-only; the shipped notification slice is a
follow-up implementation.

### 4.1 Progress model

Current local progress is `WatchProgress { episode, currentTime, safeduration }` per
`mediaId` in `interface/src/lib/modules/watchProgress.ts`.

Proposed shape (provider-neutral):

```ts
interface AudioProgress {
  mediaId: number
  audio: 'sub' | 'dub'
  episode: number
  updatedAt: number
  syncedEpisode?: number
}

interface SeriesPreference {
  mediaId: number
  preferredAudio: 'sub' | 'dub' | 'auto'
}
```

Define a provider adapter used by AniList, MAL, Kitsu, and SIMKL:

```ts
interface TrackingProvider {
  read(mediaId: number): Promise<{ episode: number; status?: string }>
  write(mediaId: number, episode: number, status?: string): Promise<void>
}
```

Open design question to settle: providers store one progress value. Recommended policy:
push the active/preferred audio progress, never regress a provider entry, and keep the
inactive audio progress locally with `updatedAt`; if both exist, the provider receives
the maximum episode. Document the trade-off and migration from the existing store.

### 4.2 Audio classification and Prefer Dubs

1. `native.tracks(hash, id)` already returns track metadata (language/title). Map
   `jpn`/original language → sub, `eng`/dub language → dub; treat unknown as sub.
2. Add a per-series audio-track preference alongside the existing per-series subtitle
   memory in `player/subtitles.ts`; expose it through the player track menu.
3. Add `preferDubs` to `settings/defaults.ts`; when on, select the dub track if
   present, otherwise fall back to sub and surface a small label.
4. Improve multi-audio labels using language + track title (“Japanese”, “English
   Dub”, etc.) and show the active mode in the player.

### 4.3 Release feeds

Compare, in the design doc:

- AniList airing schedule (sub dates only; already integrated)
- MAL-Dubs / AniSchedule (dub dates; external datasets, licensing/maintenance)
- A first-party cached feed

Decide mirror vs first-party before implementation. Define a cached
`ReleaseEvent { mediaId, episode, audio, airAt, source }` model and a refresh policy
with rate limits and offline fallback.

### 4.4 Notifications

1. In-app notification center/store with read state, batching, dedupe key
   `mediaId:episode:audio`, and filters (list status, sub/dub, hentai).
2. OS notifications through Tauri’s notification plugin; tray badge if available.
3. Poll only while the app runs, with backoff and no notifications when offline or
   paused. If background delivery is required, add a Rust scheduler; design it
   explicitly rather than polling from a hidden webview.
4. Dedupe against the feed and against already-watched episodes.

### 4.5 Implementation order after the design

**Status: slice E (in-app center) is partially implemented; A–D and OS notifications
are not.** The first slice lives in
`interface/src/lib/modules/notifications.ts` and
`interface/src/lib/components/ui/sidebar/NotificationCenter.svelte`:

- AniList list cache → persisted `releaseNotifications` (bounded to 200 entries).
- Dedupe key `mediaId:episode:sub`; read state survives refresh.
- Latest weekly episode derived from `nextAiringEpisode`; skips watched episodes.
- 15-minute foreground poll, offline guard, visibility refresh, `releaseNotifications`
  setting, bell + unread badge, mark-one/all-read and clear.
- Unit tests cover generation, watched/upcoming skips, dedupe/read-state merging, and
  read/clear actions.

Still to do:

1. Audio progress store + migration (A).
2. Track classification, player preference, Prefer Dubs (B).
3. Provider adapters (C).
4. Feed adapter + cached per-media airing schedule; licensed dub source (D).
5. OS notifications, batching, filters, tray badge (E/F remainder).
6. Tests: provider mocks, conflict resolution, track selection.

**Acceptance:** reviewed design doc with a data-source decision and a PR breakdown that
can be estimated; no licensing ambiguity left.

## 5. NZB/NNTP decision gate

**Decision:** 1–2 days · **Implementation if yes:** 3–5 weeks

Decide first: is Usenet a supported product surface (provider accounts, support
burden, legal exposure, settings), or should NZB stay unsupported and the UI be
cleaned up?

If **yes**, reuse the Phase 3 `FileSource` overlay and split into five PRs:

1. **Parser** — `src-tauri/src/torrent/source/nzb/parser.rs`: `quick-xml`, gzip
   (`.nzb.gz`), file/segment metadata, subject/bytes/date; fixtures and parser tests.
2. **NNTP client** — `nntp.rs`: pooled TLS connections (`tokio-rustls`),
   `AUTHINFO USER/PASS`, `BODY <message-id>`, dot-unstuffing, yEnc decode, per-article
   timeout/retry, missing-article handling, pool-size limits. Test against a mock NNTP
   server.
3. **Mapping/index** — `mod.rs`: map torrent files by name/path, then size; probe
   segments at 0/25/50/75%; build a segment index; `read_range` fetches covering
   articles (upstream batches ~6) and trims. Implement `create_nzb`, register/cleanup,
   and validate settings before connecting.
4. **Frontend/errors** — enable NZB settings, surface auth/DNS/article errors through
   `native://error`, never log credentials.
5. **End-to-end** — fixture NZB + mock server play/seek; document approximate progress
   for source-backed files.

If **no**, remove or keep labeling the NZB settings and mark Phase 4 closed in
`BACKEND_PARITY_PLAN.md`.

**Acceptance:** a written go/no-go with rationale; if go, an NZB-only torrent plays and
seeks and failures are actionable.

## 6. Remote access

**Status (2026-12-06): core landed.** Protocol, TLS/CA generation, mDNS/NAT, server,
API surface, and remote subtitle callbacks are implemented. CA installation UX, error
subscriptions, casting callbacks, and Windows firewall testing remain. The branch was
merged and deleted.

**Branch prefix:** `feat/remote-access` · **Size:** L (4–6 weeks) · **Historical:
after the NZB decision**

Port `torrent-client/host/` behavior against `interface/src/lib/modules/remote.ts`
(`abslink` EventSource + POST, HKDF/AES-GCM, `hayase.local`). Split:

1. **Protocol spike (3–5 days):** minimal server implementing the `abslink` subset;
   Node harness using the existing `remote.ts` client; verify session key derivation,
   AES-GCM framing, event delivery, and request/response round-trips.
2. **TLS + auth (1–2 weeks):** HTTP/2 TLS server (`axum-server`/`h2`), per-install CA
   (`rcgen`), pairing key, origin checks, rate limits, no unauthenticated file access.
3. **Discovery + NAT (1 week):** mDNS (`mdns-sd`), NAT-PMP/UPnP (`natpmp`,
   `igd-next`), `off`/`local`/`localAndRemote` modes; LAN URLs must not use loopback.
4. **API surface (1–2 weeks):** expose torrent/library/attachments/stream URLs over the
   channel; session-scoped stream tokens; clean teardown.
5. **Hardening + docs (1 week):** Windows firewall behavior, protocol error paths,
   reconnect, tests, enable the settings UI and remove the “unsupported” label.

**Risks:** TLS trust on first use, NAT traversal, protocol drift with upstream. Keep
the remote UI disabled until discovery and playback work on Windows.

**Acceptance:** a second device on the LAN can pair, browse the library, and play a
torrent through the host; unauthenticated requests are rejected.

## 6A. Casting completion (L)

**Branch prefix:** `feat/casting-*` · **Size:** L, split into small PRs

A direct Hayase port is not plausible. The UI sender is the browser Presentation API
(`interface/src/lib/modules/chromecast.ts`); the real senders are Node modules in
`torrent-client/chromecast` and `torrent-client/dlna`. Tauri webviews do not provide
`PresentationRequest`, and Anesa's backend is Rust. The landed native CASTV2 slice is
the correct port path.

Already landed:

- mDNS `_googlecast._tcp.local.` discovery with friendly-name TXT records.
- CASTV2 protobuf/TLS transport, receiver launch, media `LOAD`, `PING`/`PONG`,
  close, session reuse, and mock-device tests.
- `cast_discover`/`cast_play`/`cast_close` commands, bridge events, a device snapshot
  for late subscribers, and player UI wiring.
- LAN stream URLs from the torrent backend (not loopback).

Next PRs:

1. **Media status/control:** CASTV2 `PAUSE`, `PLAY`, `SEEK`, `STOP`, `GET_STATUS`;
   parse `currentTime`, `duration`, `playerState`, `volume`; emit a
   `native://cast-status` event and expose pause/seek in `castplayer.svelte`.
2. **Metadata:** send title/poster/episode in `LOAD`; decide whether to port the
   upstream custom `tracks`/`subtitle` namespace or keep native-only rendering.
3. **DLNA:** SSDP discovery + SOAP `AVTransport`/`ConnectionManager` as a separate
   sender; do not pretend it is a CASTV2 extension.
4. **Remote access:** proxied cast callbacks once the remote channel supports more
   callback types.
5. **Verification:** Windows-first LAN playback; document unsupported codecs and
   platforms.

Acceptance: a LAN Chromecast plays an episode from the Anesa stream URL and the UI
shows device-reported state; DLNA is either implemented or clearly marked unsupported.

## 6B. Phase 9 cleanup and security (M, next backend priority)

Phase 9 runs before Phase 8 plugins.

1. `AppError` enum with stable codes mapped to `native://error`.
2. OS-keychain auth-token storage with migration from `localStorage`.
3. DNS-rebinding defense in the webseed/NZB fetcher; path/SSRF tests for every
   path/URL command.
4. Keep clippy, dependency review, and the bridge-shim contract test required; keep
   the audit jobs green and make them blocking once advisories are triaged.
5. Docs updates as modules land.

Acceptance: classified errors, no plaintext tokens at rest, and security tests cover
the command surface.

## 7. Verification and rebrand tail

**Branch:** `chore/rebrand-tail` · **Size:** S, ongoing

### 7.1 Manual verification matrix

| Check | Windows | macOS | Linux |
|---|---|---|---|
| Peerless HTTP webseed play/seek | required | smoke | smoke |
| Bad webseed URL/auth error | required | smoke | smoke |
| Discord IPC (running client) | required | n/a | n/a |
| OS accent color | required | smoke | smoke |
| `anesa://` OAuth redirect | required | smoke | smoke |
| Tray/hide-to-tray | required | smoke | smoke |
| Update page opens release | required | smoke | smoke |

Run this before publishing each release; automate the webseed/seek part later if a
fixture server is added.

### 7.2 Rebrand inventory

See [`REBRAND_PLAN.md`](REBRAND_PLAN.md) for candidates, inventory, and phasing. The
interim user-facing name is **Anesa**; keep `hayase://` registered for OAuth and keep
the bundle identifier `com.github.apfelchorle.anesa`.

Applied on PR #37: `productName`, bundle descriptions, window title, tray
menu/tooltip, app `<title>`, user agent, tracker client name, NAT label, release name,
safe settings/error strings, and the rebrand plan itself.

Remaining in the rebrand track:

- README/feature prose and screenshots that still show Hayase branding.
- OAuth app names and redirect URIs; add `anesa://` as the preferred alias while
  keeping `hayase://`.
- IRC channel `#hayase-4e63ad915` — **defer** until a replacement channel exists.
- `localStorage` keys — **do not rename without a migration**.
- Final name choice, icon/wordmark, installer/package names, and download pages.

Do not bundle future rebrand work with webseed, casting, or remote-access work. Keep
the `hayase.ani.zip` referer and `hayase.local` mDNS name: they are external protocol
requirements, not branding.

### 7.3 Volume-boost decision

Resolved: keep the current 2× cap. `ROADMAP.md`, `FEATURE_MAP.md`, and the player
implementation agree. Revisit only if clipping tests justify a change.

## 8. PR sequence and timeline

| Order | Branch | Scope | Est. | Depends on |
|---|---|---|---|---|
| — | `fix/issue-36-tailwind-v4-ui` (PR #37) | Tailwind v4 parity + notification center + interim Anesa branding + docs refresh | done, unmerged | — |
| 1 | `chore/phase-9-*` | AppError, keychain, hardening tests | 2–4 d | PR #37 |
| 2 | `feat/audio-progress` | M2 A/B: audioProgress, classification, Prefer Dubs | 2–4 d | PR #37 |
| 3 | `feat/provider-progress` | M2 C: provider adapters/conflict policy | 2–3 d | audio-progress |
| 4 | `feat/release-feed` | M2 D: cached feed + licensed dub adapter decision | 2–3 d | audio-progress |
| 5 | `feat/notifications-os` | M2 E/F: OS notifications, filters, tray | 3–4 d | release-feed |
| 6 | `feat/casting-controls` | CASTV2 status/pause/seek/metadata | 3–5 d | PR #37 |
| 7 | `feat/casting-dlna` | DLNA discovery/transport (or explicitly unsupported) | 1–2 w | casting-controls |
| 8 | `feat/remote-*` | CA UX, error/casting callbacks, firewall testing | 1–2 w | Phase 9 |
| 9 | `feat/nzb-*` **or** close gate | Phase 4 only if the product decision is yes | 3–5 w | decision |
| 10 | `chore/rebrand-tail` | final-name decision, brand assets, artifact rename (interim Anesa already on PR #37) | 1–2 d | name choice |

Parallel tracks: Phase 9 and M2 should not touch the same Rust modules; casting and
remote-access callbacks overlap and should be sequenced. Keep each PR single-purpose.

## 9. Verification commands

In this container, prefix Node/pnpm commands with
`PATH=/tmp/node-v22.23.5-linux-x64/bin:$PATH`.

From `interface/`:

```bash
pnpm install --frozen-lockfile
pnpm run sync
pnpm run lint
pnpm run gql:check
pnpm run check
pnpm run build
pnpm run test:unit
```

From the repository root:

```bash
node src-tauri/tests/bridge-shim.mjs
```

From `src-tauri/` (CI or a Rust-capable machine):

```bash
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --lib
cargo audit
```

Release verification: dispatch `Release`, confirm the draft contains every asset in
§1.4, smoke-test on Windows, then publish. `v6.5.68` already passed this check.

## 10. Open decisions

1. App version scheme: keep `6.5.68`-style alignment with the vendored interface and
   bump per release. Current single-source check passes.
2. Internal AniList API: removed from the UI; keep the rejecting stub. Revisit only
   with a validated proxy/cookie design.
3. Dub/release feed: sub-only AniList for v1; do not mirror unlicensed dub datasets.
   Choose a licensed source before enabling dub notifications.
4. NZB: in scope (5 PRs) vs. unsupported (clean up UI). Not started.
5. Remote access: finish CA install UX and callback coverage before enabling remote
   casting.
6. Volume boost: 2× is final for now.
7. Final rebrand name: choose from `REBRAND_PLAN.md`; Anesa is the interim name.
