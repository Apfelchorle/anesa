# Anesa — next moves

Prepared 2026-12-03 after cloning:

| Repo | HEAD | Role |
|---|---|---|
| `anesa` (private) | `be2b461` master | Tauri 2 + Rust port; Phase 0–2 merged; interface vendored at 6.5.65 |
| `interface` | `d212c903` (6.5.67) | Upstream SvelteKit UI; 2 commits ahead of the vendored copy |
| `electron` | `9bdd15b` | Backend reference used by `BACKEND_PARITY_PLAN.md` |
| `torrent-client` | `main` | Reference for Phase 3 (`webseed/http.ts`); cloned for the port |

Anesa is **not** a GitHub fork of Hayase — it is an independent Tauri port that vendors
`interface/`. Upstream UI updates must be ported manually (the repo history shows this:
"sync interface to upstream" commits). `electron` and `torrent-client` are references,
not merge sources.

## Move 1 — Sync vendored interface to 6.5.67 (S, ~30 min)

Upstream added three small fixes after the vendored 6.5.65 snapshot; none are present:

| Upstream | Files | Change |
|---|---|---|
| `42d4ea76` fix: defaultplaybackrate | `player/bunny/bunny.svelte`, `player/player.svelte` | export `defaultPlaybackRate`; add it to the `video` Pick type; `$: if (video) video.defaultPlaybackRate = $playbackRateStore` |
| `d212c903` fix: modals in setup | `extensions/ExtensionInstallPrompt.svelte` | `onMount` guard before fetching the manifest |
| `d212c903` | `routes/setup/Footer.svelte` | add `shrink-0` to the spinner and Badge classes |
| both | `interface/package.json` | bump version to `6.5.67` |

Branch `chore/interface-6.5.67`, run `pnpm test` + `pnpm build`, open PR. Tiny risk; do
this first so the next feature branch starts from a clean sync baseline.

## Move 2 — Phase 3: HTTP webseeds (M/L, ~1.5–2 weeks)

Goal: a torrent with no peers but a valid HTTP webseed plays and seeks. This is the
top item in both `ROADMAP.md` and `BACKEND_PARITY_PLAN.md`.

1. **Spike (1–2 days):** add `SourceReader` behind a local axum Range server; prove
   `AsyncRead + AsyncSeek` semantics, chunk cache, and a 32 MiB head read/seek.
2. **Source layer:** `src-tauri/src/torrent/source/mod.rs`
   - `FileSource { fn len(&self); async fn read_range(start, len) }`
   - `SourceRegistry` keyed by `(infohash, file_id)`
   - `SourceReader` with pending-fetch state and a 4–8 MiB chunk cache
3. **HTTP source:** `src-tauri/src/torrent/source/http.rs`
   - Port `torrent-client/webseed/http.ts`: `Range: bytes=start-end`, optional
     `Authorization`, 206/200/416 handling, 5 retries, 429 `Retry-After`, 60 s timeout,
     token-bucket rate limit.
   - Reuse `net::HttpClients` so DoH applies.
4. **Wire-up:** implement `create_http_webseed` in `rqbit.rs` (currently a stub), and
   hook `open_seekable_file_stream` (`rqbit.rs:663`) so `open_file_stream` and
   `read_file_range` inherit the overlay. Keep the librqbit stream as fallback.
   Resolve the file by: single file → explicit `fileIndex` → basename match.
   Clean up the registry on torrent delete. Progress stats for source-backed files are
   approximate; document that.
5. **Tests:** local axum server covering 206, 200-ignored-Range, auth, 416, 429, slow
   response; SourceReader seek across chunk boundaries; play/seek acceptance.
6. **Gate:** `cargo fmt --check`, `cargo test --lib`, bridge-shim, frontend checks.

Do not start NZB/NNTP (Phase 4) before this overlay lands; it is the prerequisite.

## Move 3 — Parallel small wins (S/M)

From the roadmap's "visible wins" milestone, in order:

1. Volume boost above 100% (Web Audio gain up to 3×).
2. Per-series subtitle-track memory.
3. Discord Rich Presence (`src-tauri/src/discord.rs`, client ID
   `954855428355915797`, debounce ~2 s, reconnect/backoff; wire
   `toggleDiscordDetails`, `setMediaSession`, `setPositionState`,
   `setPlayBackState`). Currently stubbed and labeled unsupported.

Volume boost and subtitle memory are frontend-only; Discord is the first backend module
of Phase 5 and can run parallel to webseed work.

## Move 4 — Upstream tracking

- Re-check `hayase-app/interface` before each feature branch; port only the deltas that
  touch vendored files, and bump the version in `interface/package.json`.
- `electron` HEAD `9bdd15b` already matches the plan's reference. Watch
  `torrent-client` for `03c1445` (NNTP) only when Phase 4 starts.
- Rebrand (`hayase://` → `anesa://`) is listed before Phase 3 in the backend plan, but
  it is blocked on OAuth redirect URIs with AniList/MAL/etc. Recommendation: ship an
  `anesa://` alias in a separate PR after Phase 3, and keep `hayase://` registered
  for compatibility; do not bundle it with the webseed work.

## Environment note

This machine currently has no Node, pnpm, or Rust (`which` is empty for all). Options:

- Install user-local Node 22.19.0 + pnpm 10.28.0 and rustup stable; Tauri Linux system
  deps (`libwebkit2gtk-4.1-dev`, `libsoup-3.0-dev`, etc.) need root.
- Or lean on the existing GitHub Actions CI (frontend lint/check/build + bridge shim +
  `cargo fmt`/`cargo test`) for verification. Windows remains the priority platform;
  local Linux checks are still useful for the Rust source layer.

## Recommended order

1. Move 1 today (sync 6.5.67).
2. Webseed spike, then Phase 3.
3. Volume boost + subtitle memory while Phase 3 is in review.
4. Discord RPC, then dub/sub + notification design spike.

## Status update — PR branch

- Move 1: interface `6.5.68` sync applied (`6.5.67` fixes + `58ddd88a` tablet login fix).
- Move 2: HTTP webseed source layer implemented (`FileSource`, `SourceRegistry`, `SourceReader`, `HttpSource`, `SeekableStream`); `create_http_webseed` implemented; `open_seekable_file_stream` overlay wired; registry cleanup added; `createHTTPWebSeed` bridge wired; `SourceReader` boundary-tail caching fixed.
- Move 3: volume boost implemented (`2x` in Bunny `AudioOutput` and HTML `<video>` with `[0, 1]` media-element clamping); per-series subtitle memory implemented; Discord Rich Presence implemented and wired (with `details_url` and session-position preservation fixes).
- Documentation updated: `FEATURE_MAP.md`, `ROADMAP.md`, `BACKEND_PARITY_PLAN.md`, and `FILES.md` aligned with PR #11.
- Not verified manually: peerless webseed end-to-end play/seek; actual Discord IPC against a running Discord client.
- Rebrand remains skipped.
