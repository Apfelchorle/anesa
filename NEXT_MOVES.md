# Anesa — next moves

Updated 2026-12-05 against `master` (`36037c1`). Detailed work breakdowns, file
references, PR sequencing, and acceptance checks are in
[`documentation/IMPLEMENTATION_PLAN.md`](documentation/IMPLEMENTATION_PLAN.md).

| Repo | HEAD | Role |
|---|---|---|
| `anesa` (private) | `36037c1` master | Tauri 2 + Rust port; Phases 0–3, Discord RPC, and Phase 5 polish merged |
| `interface` | `58ddd88a` (`6.5.68`) | Upstream SvelteKit UI; identical commit to the vendored `anesa/interface` |
| `electron` | `9bdd15b` | Backend behavior reference (`BACKEND_PARITY_PLAN.md`) |
| `torrent-client` | `main` | Reference for HTTP webseeds and future Phase 4 NZB (`webseed/nzb.ts`) |

Anesa is **not** a GitHub fork of Hayase — it is an independent Tauri port that vendors
`interface/`. Upstream UI updates must be ported manually; `electron` and
`torrent-client` are behavior references, not merge sources.

## State check — 2026-12-05

- PR `#13` (release artifacts, version sync, reusable CI, release gating) is merged.
  PR `#14` (clippy gate + dead-code cleanup) is open, green, and mergeable; merge it
  before starting the next branch.
- No open issues. The only open PR is `#14`.
- **Release verification is deferred by request.** `#13` set `bundle.targets` to
  `"all"`, added `scripts/version.mjs`, and gated releases on CI, but no `v6.5.68`
  tag or draft release has been produced yet. When resumed: dispatch `Release`,
  confirm `.deb`/AppImage/`.rpm`, NSIS/`.msi`, and `.dmg`/`.app.tar.gz` in the draft,
  smoke-test Windows, then publish.
- **Versioning is now single-source:** app version `6.5.68` lives in `package.json`,
  `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, and `Cargo.lock`;
  `interface/package.json` tracks the upstream interface version independently.
- **Dependabot is still blocked:** `interface/package.json` pins `cross-spawn` below
  the fix through the existing `overrides` block, `.github/dependabot.yml` does not
  exist, and GitHub reports 14 alerts on `master` (1 critical, 4 high, 8 moderate,
  1 low). No Dependabot PRs are open.
- **Remaining CI gaps:** no `cargo audit`, `pnpm audit`, dependency review, or
  frontend unit tests. Clippy becomes a hard gate once `#14` merges.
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

## Move 2 — CI, supply-chain and test hardening (S/M, next)

From `CI_IMPROVEMENTS.md` and `ROADMAP.md` §2.D–E.

1. ~~Clean the 11 dead-code warnings and add `cargo clippy -D warnings`.~~ Done in
   PR `#14` (pending merge).
2. Add `cargo audit` and `pnpm audit` jobs, plus `.github/dependabot.yml` for Cargo,
   npm, and GitHub Actions (weekly), and the dependency-review action on PRs.
3. Fix `cross-spawn` with a pnpm override to `>=7.1.2` (move the existing
   `overrides` block to `pnpm.overrides`), regenerate `interface/pnpm-lock.yaml`, and
   confirm `pnpm run lint`/`check`/`build` still pass. Then triage the remaining
   alerts (1 critical, 4 high, 8 moderate, 1 low).
4. Add the first Vitest suite (`images.ts`, `watchProgress.ts`, settings defaults) and
   run it in `ci.yml`.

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

## Recommended order (release verification skipped)

1. Merge PR `#14`; no new branch until it lands.
2. **Move 2** now: `chore/ci-hardening` (audits, Dependabot, dependency review,
   `cross-spawn`), then `chore/vitest`. This is the smallest work with the widest
   payoff and unblocks safe dependency updates.
3. **Move 3** (`chore/contract-cleanup`): small, removes a dead user-facing setting,
   and settles the internal-AniList question before more native surface is touched.
4. **Move 4** (`docs/dub-sub-notifications`) as a design spike, in parallel with
   Move 3. It needs no release artifacts.
5. **Move 5** NZB go/no-go decision. If declined or deferred, start **Move 6** remote
   access.
6. **Move 7** manual platform checks and rebrand tail continue alongside; the release
   checks wait until release verification is resumed.

Parallel tracks: 2 (CI/Vitest) and 4 (design) can run together; 3 can land any time;
5/6 are the large feature tracks. Keep each PR single-purpose.
