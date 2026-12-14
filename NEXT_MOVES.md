# Anesa — next moves

Updated 2026-12-06 against PR #37 (`fix/issue-36-tailwind-v4-ui`), `master`
(`970250e`), and the published `v6.5.68` release. Detailed work breakdowns, file
references, PR sequencing, and acceptance checks are in
[`documentation/IMPLEMENTATION_PLAN.md`](documentation/IMPLEMENTATION_PLAN.md).

| Repo | HEAD | Role |
|---|---|---|
| `anesa` (private) | `master` `970250e`; PR #37 branch | Tauri 2 + Rust port; Phases 0–3, Discord RPC, casting core, remote-access core, Phase 5 polish |
| `interface` | `58ddd88a` (`6.5.68`) | Upstream SvelteKit UI; vendored into `anesa/interface` |
| `electron` | `9bdd15b` | Backend behavior reference (`BACKEND_PARITY_PLAN.md`) |
| `torrent-client` | `main` | Reference for HTTP webseeds, Chromecast/DLNA, and future Phase 4 NZB |

Anesa is **not** a GitHub fork of Hayase — it is an independent Tauri port that vendors
`interface/`. Upstream UI updates must be ported manually; `electron` and
`torrent-client` are behavior references, not merge sources.

## State check — 2026-12-06

- **Release `v6.5.68` is published.** GitHub lists Linux (`.deb`, AppImage, `.rpm`),
  Windows (NSIS, `.msi`), and macOS x64/arm64 (`.dmg`, `.app.tar.gz`) assets. The
  earlier “verification deferred” note is obsolete.
- **Tailwind v4 regressions are fixed on PR #37.** All seven issue #36 regressions,
  the three transform regressions, and the v3 parity follow-up are on
  `fix/issue-36-tailwind-v4-ui`. Verification after the final slice:
  `pnpm run check` 0 errors / 141 warnings, lint clean, 17/17 unit tests, production
  build succeeds. The PR is intentionally **unmerged**.
- **Branch cleanup is done.** Nine stale remote branches were deleted
  (`chore/*`, `dependabot/*`, `docs/dub-sub-notifications`, `feat/casting-chromecast`,
  `feat/remote-access-protocol`). Only `master` and the PR branch remain.
- **Notification center first slice is implemented.** AniList sub-only release feed,
  persisted read state, dedupe key `mediaId:episode:sub`, 15-minute foreground poll,
  bell + unread badge in the sidebar, and a `releaseNotifications` setting. No OS
  notifications, batching, list-status filters, dub dates, or tray badge yet.
- **Casting is partial, not a stub.** Native mDNS discovery, CASTV2 transport,
  receiver launch, media `LOAD`, session close, Tauri commands, bridge wiring, and the
  player UI exist. Pause/seek/status, metadata/tracks/subtitles, and DLNA remain.
- **Phase 9 is the next backend priority; Phase 8 plugins stay deferred.**
- **Docs were re-verified** against code and the release. Stale claims (casting stub,
  release deferred, missing tests/audits) were corrected.

## Move 1 — Finish and review PR #37 (in progress, do not merge yet)

PR [#37](https://github.com/Apfelchorle/anesa/pull/37) is the single delivery vehicle
for the Tailwind parity work and the notification-center slice.

1. Keep the branch green: `sync`, lint, `gql:check`, `check`, unit tests, build, and
   `node src-tauri/tests/bridge-shim.mjs`.
2. Review the diff for accidental v3/v4 spacing or transition overrides. Do not add a
   custom `space-x/y` utility: Tailwind still emits its own rule and flex-column
   spacing doubles.
3. Update the PR body with the final verification block and the notification/casting
   scope.
4. **Do not merge** until the user explicitly asks. Platform/GUI smoke tests remain
   unverified in this environment.

## Move 2 — Phase 9 cleanup and security first (M, next backend track)

Phase 9 now precedes Phase 8. Phase 8 (plugins) stays deferred.

1. Introduce an `AppError` enum with stable codes and map it to `native://error`
   payloads; replace ad-hoc `String` errors incrementally.
2. Move provider auth tokens from `localStorage` to the OS keychain (`keyring` or
   Stronghold), with a one-time migration.
3. Add path-traversal and SSRF tests for every command that accepts a path or URL;
   add a DNS-rebinding check to the webseed/NZB fetcher.
4. Keep clippy, dependency review, and the bridge-shim contract test required; keep
   the `cargo audit`/`pnpm audit` jobs green, then make them blocking after advisory
   triage.
5. Update `FEATURE_MAP.md`, `FILES.md`, and `DEV_GUIDE.md` as modules land.

Acceptance: no unclassified user-facing native errors, no plaintext tokens at rest,
and security tests cover the command surface.

## Move 3 — Finish M2: dub/sub + notifications (M/L)

The design is in [`documentation/DUB_SUB_NOTIFICATIONS.md`](documentation/DUB_SUB_NOTIFICATIONS.md).

1. **Audio progress (A):** add `audioProgress` store with migration from
   `watchProgress`; tests for per-audio updates and monotonic progress.
2. **Classification + Prefer Dubs (B):** classify `native.tracks()` output, label
   Japanese/English/etc., add `preferDubs`, persist a per-series audio preference,
   and update the player precedence.
3. **Provider adapters (C):** AniList first, then MAL/Kitsu/SIMKL; never regress a
   provider entry; `effectiveEpisode = max(sub, dub)`; offline write queue.
4. **Feed adapter (D):** replace the `nextAiringEpisode` heuristic with a cached
   per-media airing schedule if rate limits allow; keep the licensed dub adapter
   disabled until a source is confirmed.
5. **Notification polish (E/F):** OS notifications via `tauri-plugin-notification`,
   batching per media, list-status/sub-dub/hentai filters, tray badge, and tests.

Acceptance: independent sub/dub progress round-trips through AniList, Prefer Dubs
selects the right track, and notifications dedupe against watched episodes.

## Move 4 — Casting completion (L)

Directly porting Hayase’s casting is **not plausible**: Hayase uses the browser
Presentation API plus Node `torrent-client/chromecast`/`dlna`. Tauri webviews do not
provide PresentationRequest, and Anesa’s backend is Rust. The native CASTV2 slice is
the correct port path.

1. Add CASTV2 media commands and status: `PAUSE`, `PLAY`, `SEEK`, `STOP`,
   `GET_STATUS`; parse `currentTime`, `duration`, `playerState`, and volume.
2. Emit session status to the UI and replace the local elapsed timer with device
   state; add pause/seek controls to `castplayer.svelte`.
3. Send media metadata (title, poster, episode) in `LOAD`; decide whether to port the
   custom tracks/subtitles namespace or keep native rendering only.
4. Re-test discovery snapshots, session reuse, close/teardown, and LAN URLs on
   Windows. Keep DLNA separate; it is SSDP + SOAP and not a direct CASTV2 extension.
5. Leave the cast UI disabled on platforms where discovery does not work.

Acceptance: a Chromecast on the LAN plays an episode from the Anesa stream URL and
the UI reflects real playback state; DLNA is either implemented or clearly marked
unsupported.

## Move 5 — Phase 4 NZB/NNTP decision gate (XL)

Usenet remains a product decision, not an implementation gap. If in scope, port
`torrent-client/webseed/nzb.ts` behind the existing `FileSource` overlay (parser,
pooled TLS NNTP, yEnc, segment index, `create_nzb`). If not, remove or keep labeling
the NZB settings and close the gate.

## Move 6 — Phase 6 remote access completion (L)

The protocol core, TLS, mDNS/NAT, server, API surface, and remote subtitle callbacks
have landed. Remaining: CA installation UX, error subscriptions, casting callbacks
over the remote channel, and Windows firewall testing.

## Move 7 — Rebrand tail (S, ongoing)

See [`documentation/REBRAND_PLAN.md`](documentation/REBRAND_PLAN.md).

1. Interim user-facing name is **Anesa**: `productName`, window title, tray, app
   `<title>`, user agent, tracker client name, package descriptions, and release name.
2. Keep `hayase://` registered for OAuth compatibility; keep the bundle identifier
   `com.github.apfelchorle.anesa`.
3. Keep `hayase.ani.zip` referer and `hayase.local` mDNS names — they are external
   protocol/service requirements, not branding.
4. Defer the IRC channel rename until a replacement channel exists.
5. Pick a final name from the candidate list before changing package/artifact names
   again.

## Recommended order

1. **PR #37** — keep green, update body, await explicit merge approval.
2. **Move 2 (Phase 9)** — small, reduces risk before more feature surface.
3. **Move 3 (M2)** — highest user-facing differentiator.
4. **Move 4 (casting)** and **Move 6 (remote access)** in parallel where platform
   testing is available.
5. **Move 5 (NZB)** decision before committing to either XL track.
6. **Move 7 (rebrand)** alongside; do not block feature work on the final name.

Parallel tracks: docs/rebrand can run anytime; Phase 9 and M2 should not touch the
same Rust modules. Keep each PR single-purpose.
