# Anesa — next moves

Updated 2026-12-05 against `master` (`d963615`). Detailed work breakdowns, file
references, PR sequencing, and acceptance checks are in
[`documentation/IMPLEMENTATION_PLAN.md`](documentation/IMPLEMENTATION_PLAN.md).

| Repo | HEAD | Role |
|---|---|---|
| `anesa` (private) | `d963615` master | Tauri 2 + Rust port; Phases 0–3, Discord RPC, casting, and Phase 5 polish merged |
| `interface` | `58ddd88a` (`6.5.68`) | Upstream SvelteKit UI; identical commit to the vendored `anesa/interface` |
| `electron` | `9bdd15b` | Backend behavior reference (`BACKEND_PARITY_PLAN.md`) |
| `torrent-client` | `main` | Reference for HTTP webseeds and future Phase 4 NZB (`webseed/nzb.ts`) |

Anesa is **not** a GitHub fork of Hayase — it is an independent Tauri port that vendors
`interface/`. Upstream UI updates must be ported manually; `electron` and
`torrent-client` are behavior references, not merge sources.

## State check — 2026-12-05

- **The 2026-12-05 Dependabot batch is cleared.** Merged: `checkout` 7,
  `upload-artifact` 7, `tauri-action` 1, `base64` 0.23, `tower-http` 0.7,
  `sysinfo` 0.40, `zbus` 6, `tailwind-variants` 4, `jsdom` 31,
  `bittorrent-tracker` 11, the `interface` minor/patch group, and the Tailwind CSS 4
  migration (#34; Dependabot #32 closed as superseded). Node is pinned to `22.23.5`
  in `ci.yml` and `release.yml` because jsdom 31 requires ≥ 22.22.2.
- **`bittorrent-tracker` 11 risk accepted:** it keeps `ip@2.0.1`
  (GHSA-2p57-rm9w-gvfp) transitively. Only the client WebSocket tracker is bundled;
  the advisory is in the tracker-server UDP parser's `isPublic()`, which is never
  imported. Rationale recorded on #31.
- **Release verification is deferred by request.** `#13` set `bundle.targets` to
  `"all"`, added `scripts/version.mjs`, and gated releases on CI, but no `v6.5.68`
  tag or draft release has been produced yet. When resumed: dispatch `Release`,
  confirm `.deb`/AppImage/`.rpm`, NSIS/`.msi`, and `.dmg`/`.app.tar.gz` in the draft,
  smoke-test Windows, then publish.
- **Versioning is now single-source:** app version `6.5.68` lives in `package.json`,
  `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, and `Cargo.lock`;
  `interface/package.json` tracks the upstream interface version independently.
- **CI is fully gated:** clippy, `cargo audit`, `pnpm audit`, dependency review,
  frontend unit tests, and Dependabot are all in place; no open CI gaps.
- **Dead contract methods remain:** `transparency`, `setExperimentalGPU`, and
  `updateToNewEndpoint` are logged stubs; `unsafeUseInternalALAPI` rejects. They are
  dead in Electron's preload too.

## Move 1 — Release pipeline and versioning (done; verification deferred)

PR `#13` set `bundle.targets` to `"all"`, aligned the app version to `6.5.68`, added
`scripts/version.mjs` (`version:check` / `version:set`), made `ci.yml` reusable,
gated `release.yml` on CI, pinned Node `22.19.0`, verified tag/version matches, and
uploaded bundle artifacts. The release checklist is in `DEV_GUIDE.md`.

Verification (dispatch a release, inspect the draft, smoke-test Windows, publish) is
explicitly deferred. Do not tag `v6.5.68` until that check is resumed.

## Move 2 — CI, supply-chain and test hardening (done)

From `CI_IMPROVEMENTS.md` and `ROADMAP.md` §2.D–E. All four items are in place:

1. Clippy gate and dead-code cleanup (PR `#14`).
2. `cargo audit` and `pnpm audit` jobs, `.github/dependabot.yml` for Cargo, npm, and
   GitHub Actions, and the dependency-review action on PRs.
3. `cross-spawn` override plus the 2026-12-05 Dependabot batch (see State check).
4. Vitest suites (`images.ts`, `watchProgress.ts`) run in `ci.yml`.

Acceptance met: CI blocks on lint/type/build, tests, clippy, and audits; Dependabot
PRs open and pass.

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

## Recommended order (release verification skipped)

1. **Move 3** (`chore/contract-cleanup`): small, removes a dead user-facing setting,
   and settles the internal-AniList question before more native surface is touched.
2. **Move 4** (`docs/dub-sub-notifications`) as a design spike, in parallel with
   Move 3. It needs no release artifacts.
3. **Move 5** NZB go/no-go decision. If declined or deferred, start **Move 6** remote
   access.
4. **Move 7** manual platform checks and rebrand tail continue alongside; the release
   checks wait until release verification is resumed.

Parallel tracks: 3 and 4 can run together; 5/6 are the large feature tracks. Keep each
PR single-purpose.
