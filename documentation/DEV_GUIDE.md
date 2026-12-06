# Developer Guide

## New developers — start here

1. Read [`ARCHITECTURE.md`](ARCHITECTURE.md) for the system overview.
2. Read [`FILES.md`](FILES.md) for the file index.
3. Set up the dev environment (see README Quick start).
4. Run `pnpm tauri dev` from the repo root (with `interface` running `pnpm dev` in another terminal; `devUrl` is `http://localhost:7344`).
5. Pick a small issue; ask in the repo's discussions.

### Key concepts

- **Backend = Rust (Tauri 2)**. All torrent/media logic lives in `src-tauri/src`. Commands are declared in `commands.rs` and registered in `lib.rs`.
- **Frontend = SvelteKit**. Pages in `interface/src/routes`, shared logic in `interface/src/lib`.
- **Bridge**: `src-tauri/init-bridge.js` is injected into the webview and is the only active bridge. The old `bridge/native-bridge.ts` scaffold has been removed.
- **Torrent backend trait**: `TorrentBackend` in `torrent/mod.rs`. `RqbitBackend` implements it; `StubTorrentBackend` is the degraded fallback.
- **Streaming**: media is served over `127.0.0.1:{port}/stream/{token}/{hash}/{file_id}/{filename}` with Range support.

### Common tasks

| Task | Where |
|------|-------|
| Add a Tauri command | `src-tauri/src/commands.rs` + register in `lib.rs` |
| Add a frontend page | `interface/src/routes/app/.../+page.svelte` |
| Add a settings field | `settings.rs` + settings UI |
| Touch torrent logic | `torrent/rqbit.rs` + `torrent/mod.rs` trait |
| Touch subtitles | `torrent/subtitles.rs`, `torrent/ebml.rs`, `media.rs`, frontend `subtitles.ts` |

### Code style

- Rust: `cargo fmt`, `cargo clippy`. Errors via `Result<T, String>`.
- Unsupported commands: call `warn_once!(...)` and either return a clear `Err` or
  document why a silent result is correct. Do not add new silent no-ops.
- TS/Svelte: `pnpm lint`, `pnpm check`. Prefer existing patterns (stores, `native.*`).
- Commits: conventional-ish; use `[skip ci]` for doc-only changes.

### CI

`.github/workflows/ci.yml` runs on every pull request and on pushes to `master`/`main`:

- Frontend: `pnpm install --frozen-lockfile`, `sync`, `lint`, `gql:check`, `check`,
  `build`, `test:unit`, then the bridge-shim test.
- Rust: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, and
  `cargo test --lib`.
- Audit: `pnpm audit --audit-level high` and `cargo audit` (non-blocking until the
  existing advisories are triaged).

Dependabot keeps Cargo, npm, and GitHub Actions current; dependency review runs on
pull requests.

## Senior developers — reference

### Invariants

- `validate_infohash` / `validate_*` must be called in every command touching user input.
- `TorrentBackend` is `Send + Sync`; implementations must be too.
- `ensure_media_meta` is per-file locked; do not open parallel streams for the same file.
- `SubtitleTapRegistry` uses a `std::sync::Mutex`; never hold it across `.await`.
- Frontend `native.subtitles` is registered once per (hash, id); backend dedups via `claim_extractor`.

### Carried interface patches

`interface/` is a vendored copy of the upstream Hayase UI (see the version table in
`NEXT_MOVES.md`). Record local deviations here so they survive the next upstream sync:

- Settings → App: the "Use Internal AniList API" card was removed because Tauri does
  not expose the webview cookie jar needed for the request rewrite.
  `native.unsafeUseInternalALAPI` remains an explicit rejecting stub in
  `init-bridge.js` for the pinned `native` contract.
- `hayase://` stays registered alongside `anesa://` for OAuth compatibility.

### Subtitle pipeline (post-fix)

```
player reads bytes ──► stream_server TapReader ──► SubtitleTapRegistry
                                                          │
                                                          ▼
                                            run_subtitle_extractor
                                            (metadata via ranged read,
                                             then sequential full-file read)
                                                          │
                                                          ▼
                                            publish_cues ──► cue_tx (broadcast)
                                                          │
                                                          ▼
                                            torrent_subtitles command
                                            ──► emit('torrent://subtitle')
                                                          │
                                                          ▼
                                            frontend processChunk (ms)
```

### Pitfalls

- `matroska::Matroska::open` follows SeekHead; on partial files it can fail. Prefer stream reads.
- `TimestampScale` is ns/tick (default 1_000_000 = ms). Cue time = `tick * scale / 1e6`.
- `matroska_demuxer` is no longer used; do not reintroduce.
- Frontend `processChunk` expects **milliseconds**, not seconds.
- CORS: external API calls from the webview may be blocked; use the Rust proxy when needed.

### Release

- `.github/workflows/release.yml` builds Tauri bundles on `v*` tags (or manual
  dispatch), not on every `master` push. The release job first calls the reusable
  `.github/workflows/ci.yml`, so a red CI run blocks publishing.
- The app/release version lives in `package.json`, `src-tauri/Cargo.toml`, and
  `src-tauri/tauri.conf.json`. Keep them in sync with:
  - `pnpm version:check` — fail if they differ (also run in CI).
  - `pnpm version:set 6.5.69` — update all three plus the `hayase-tauri` entry in
    `src-tauri/Cargo.lock`.
- `src-tauri/tauri.conf.json` uses `"bundle": { "targets": "all" }`, so releases emit
  `.deb`/AppImage/`.rpm` on Linux, NSIS/`.msi` on Windows, and `.dmg`/`.app.tar.gz` on
  macOS. macOS builds are currently unsigned.
- Release checklist:
  1. `pnpm version:set <version>` and commit the version bump.
  2. Run the local checks in `documentation/IMPLEMENTATION_PLAN.md` §9.
  3. Tag `v<version>` and push the tag (or dispatch the workflow).
  4. Wait for all four matrix jobs and inspect the draft release assets.
  5. Smoke-test on Windows, then publish the draft.
- `v6.5.68` has been published with the full asset matrix; use it as the reference
  release for artifact names. The product name is being rebranded to **Anesa**; future
  artifacts will use the `Anesa` product prefix (`Anesa_<version>_*` or
  `Anesa-<version>-*` depending on the bundle format).
- Use `[skip ci]` for doc-only commits to avoid redundant builds.

### Debugging

- `RUST_LOG=debug pnpm tauri dev` for backend logs.
- Frontend: browser devtools in the webview (`open_ui_devtools`).
- Subtitle issues: check `torrent_subtitles` logs and cue `time`/`duration` values.
