# Anesa — next moves

Updated 2026-12-05 against `master` (`2c1e763`). Detailed work breakdowns, file
references, PR sequencing, and acceptance checks are in
[`documentation/IMPLEMENTATION_PLAN.md`](documentation/IMPLEMENTATION_PLAN.md).

| Repo | HEAD | Role |
|---|---|---|
| `anesa` (private) | `2c1e763` master | Tauri 2 + Rust port; Phases 0–3, Discord RPC, and Phase 5 polish merged |
| `interface` | `58ddd88a` (`6.5.68`) | Upstream SvelteKit UI; identical commit to the vendored `anesa/interface` |
| `electron` | `9bdd15b` | Backend behavior reference (`BACKEND_PARITY_PLAN.md`) |
| `torrent-client` | `main` | Reference for HTTP webseeds and future Phase 4 NZB (`webseed/nzb.ts`) |

Anesa is **not** a GitHub fork of Hayase — it is an independent Tauri port that vendors
`interface/`. Upstream UI updates must be ported manually; `electron` and
`torrent-client` are behavior references, not merge sources.

## State check — 2026-12-05

- PR `#11` (Phase 3 webseeds, Discord RPC, player wins) and PR `#12` (accent color,
  `anesa://` alias, updater cleanup) are merged. No open PRs or issues; CI is green on
  `master`.
- Vendored interface `6.5.68` is at upstream `58ddd88a`, so there is no pending UI
  delta to port right now.
- **Release is partially broken:** the last `Release` dispatch built Linux and Windows
  but both macOS jobs failed with `No artifacts were found`. `tauri.conf.json` sets
  `bundle.targets` to `["deb", "appimage", "nsis"]`, so no `.dmg`/`.app` is produced.
  The published `v6.5.65` release therefore has Linux/Windows assets only.
- **Version drift:** root `package.json`, `src-tauri/Cargo.toml`, and
  `src-tauri/tauri.conf.json` are all `6.5.65`, while `interface/package.json` is
  `6.5.68`. The next release would reuse tag `v6.5.65` unless the app version is
  bumped.
- **Dependabot is blocked:** the `cross-spawn` security update fails because the
  lockfile resolves `7.0.6` and the fixed version is `>=7.1.1` (`7.1.2` is on npm).
  `.github/dependabot.yml` does not exist yet.
- **Clippy/audit/tests:** 11 dead-code warnings, no `cargo clippy`, `cargo audit`, or
  `pnpm audit` gate, and no frontend unit tests.
- **Dead contract methods remain:** `transparency`, `setExperimentalGPU`, and
  `updateToNewEndpoint` are logged stubs; `unsafeUseInternalALAPI` rejects. They are
  dead in Electron's preload too.

## Move 1 — Fix release pipeline and versioning (S, do first)

The current release cannot ship macOS artifacts, and the app version is stale. Fix
this before adding features so every subsequent PR is releaseable.

1. Set `bundle.targets` to `"all"` (or an explicit cross-platform list including
   `dmg`/`app`) so macOS produces a `.dmg` and `.app`; Linux can also emit `rpm`.
2. Bump the app version in `package.json`, `src-tauri/Cargo.toml`, and
   `src-tauri/tauri.conf.json` to `6.5.68` (matching the vendored interface), then
   bump it once per release. Document the release checklist in `DEV_GUIDE.md`.
3. Gate `release.yml` on the same checks as CI (reusable workflow or an internal
   `verify` job), pin Node to `22.19.0` instead of `lts/*`, and upload build
   artifacts. Keep the draft release until all four platforms succeed.
4. Verify with a manual dispatch: a draft release with `.deb`, AppImage, `.rpm`,
   `.exe`, `.dmg`, and `.app.tar.gz`; the tag matches `tauri.conf.json`.

Acceptance: one manual dispatch produces a complete draft release on all platforms.

## Move 2 — CI, supply-chain and test hardening (S/M)

From `CI_IMPROVEMENTS.md` and `ROADMAP.md` §2.D–E.

1. Clean the 11 dead-code warnings (unused event constants, `playback_rate`,
   `file_disk_path`/stream accessors, `record_crash`/`clear_crashes`, `len`,
   `sender`/`subscribe`, `reset`, `looks_like_matroska`), then add a non-blocking
   `cargo clippy` job; make it `-D warnings` once clean.
2. Add `cargo audit` and `pnpm audit` jobs, plus `.github/dependabot.yml` for Cargo
   and npm (weekly) and the dependency-review action.
3. Fix `cross-spawn` with a pnpm override to `>=7.1.2` (or a parent dependency bump),
   regenerate `interface/pnpm-lock.yaml`, and confirm `pnpm test`/`pnpm build` still
   pass. Triage the remaining Dependabot alerts (1 critical, 2 high, 8 moderate per
   `CI_IMPROVEMENTS.md`).
4. Add the first Vitest suite (`images.ts`, bridge shim, settings stores) and run it in
   `ci.yml`.

Acceptance: CI blocks on lint/type/build, tests, clippy, and audits; Dependabot PRs
can open and pass.

## Move 3 — Native contract cleanup and AniList API decision (S)

From `BACKEND_PARITY_PLAN.md` §4 Phase 5 and `ROADMAP.md` §2.E.

1. Remove `transparency`, `setExperimentalGPU`, and `updateToNewEndpoint` from the
   `native` contract and `init-bridge.js` (keeping the bridge-shim contract test
   honest), or keep explicit unsupported stubs with a tracking issue. Do not leave
   silent no-ops.
2. Decide `unsafeUseInternalALAPI`: implement it as a validated Rust proxy route
   (Electron relaunches with `--use-internal-al-api`), or remove the setting. If the
   setting is removed, record it as a carried interface patch for future upstream
   syncs.
3. Keep the `hayase://` alias for OAuth; `anesa://` is already registered.

Acceptance: no dead contract entries remain without an explicit decision.

## Move 4 — Dub/sub + notifications design spike (M, product)

The highest UX differentiator and the next milestone after M1 (`ROADMAP.md` §2.A and
§3 M2).

1. Define a provider-neutral progress model for AniList, MAL, Kitsu, and SIMKL:
   separate sub/dub progress, `Prefer Dubs`, and audio-track labels.
2. Choose the dub/release feed source (mirror MAL-Dubs/AniSchedule vs. first-party)
   and document licensing/maintenance constraints.
3. Design release notifications: in-app tray, OS notifications, batching, dedupe,
   read state, and sub/dub/hentai filters.
4. Deliver a design doc plus an implementation breakdown; follow with profiles,
   custom home sections/RSS, and the generalized file manager.

Acceptance: a reviewed design doc with schema and open questions, ready to implement.

## Move 5 — Phase 4 NZB/NNTP decision gate (XL)

Usenet remains a product decision, not an implementation gap. If in scope, port
`torrent-client/webseed/nzb.ts` behavior behind the existing `FileSource` overlay:
NZB XML/gzip parser, pooled TLS NNTP client, yEnc decode, segment index, and
`create_nzb` (3–5 weeks). If not in scope, remove or keep labeling the NZB settings
and close the gate.

Do not start Phase 6 remote access before this decision if Usenet is expected soon,
because both are XL and share the source/network layers.

## Move 6 — Phase 6 remote access (L, 4–6 weeks)

If NZB is declined or deferred, start the confirmed in-scope remote-access work:
HTTP/2 TLS server with per-install CA, mDNS, NAT-PMP/UPnP, and the `abslink` channel
matching `interface/src/lib/modules/remote.ts`. Phase 7 casting follows.

## Move 7 — Desktop verification and rebrand tail (S, ongoing)

1. Manual checks on Windows first, then macOS/Linux: peerless HTTP webseed play/seek,
   bad-URL/auth errors, Discord IPC against a running client, OS accent color,
   `anesa://` OAuth redirect, tray, and the release-page updater flow. These cannot be
   verified in this Linux/no-GUI environment.
2. Finish the rebrand in a separate PR: `productName`, window titles, IRC channel
   naming, user agent, and remaining `Hayase` strings; keep `hayase://` registered.
3. Decide whether volume boost should stay at 2× (current docs) or return to 3× (the
   earlier plan); align `ROADMAP.md` and the implementation.

## Recommended order

1. Move 1 this week — unblock complete releases and correct versioning.
2. Move 2 in parallel — CI/security gates make every later PR cheaper.
3. Move 3 — small contract cleanup before touching more native surface.
4. Move 4 design spike while Move 2 is in review.
5. Decide Move 5 (NZB). If no, start Move 6 (remote access); keep Move 7 checks running
   alongside.
