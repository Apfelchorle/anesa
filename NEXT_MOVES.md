# Anesa — next moves

Updated 2026-12-04 on `feat/anesa-parity-webseed-discord` (PR `#11`):

| Repo | HEAD | Role |
|---|---|---|
| `anesa` (private) | `feat/anesa-parity-webseed-discord` (PR `#11`) | Tauri 2 + Rust port; Phases 0–3 + Discord RPC + player wins; interface at `6.5.68` |
| `interface` | `58ddd88a` (`6.5.68`) | Upstream SvelteKit UI; in sync with `anesa/interface` |
| `electron` | `9bdd15b` | Backend reference used by `documentation/BACKEND_PARITY_PLAN.md` |
| `torrent-client` | `main` | Reference for HTTP webseeds (`webseed/http.ts`) and future Phase 4 (`webseed/nzb.ts`) |

Anesa is **not** a GitHub fork of Hayase — it is an independent Tauri port that vendors
`interface/`. Upstream UI updates must be ported manually, and `electron` / `torrent-client`
are behavior references rather than merge sources.

## Completed in PR `#11` (`feat/anesa-parity-webseed-discord`)

- **Interface `6.5.68` sync:** ported `42d4ea76` (`defaultPlaybackRate`), `d212c903` (setup modals/layout), and `58ddd88a` (tablet OAuth login check).
- **Phase 3 — HTTP webseeds:** implemented `FileSource`, `SourceRegistry`, `SourceReader` (4 MiB chunk cache + boundary tail serving), `HttpSource` (Range/206/200/416, `Authorization`, retries, 429 `Retry-After`, rate limiting), `create_http_webseed`, `open_seekable_file_stream` overlay, registry cleanup, and `init-bridge.js` wiring.
- **Discord Rich Presence:** implemented `src-tauri/src/discord.rs` (dedicated IPC thread, 2 s coalescing, reconnect backoff, privacy toggle) wired to `toggleDiscordDetails`, `setMediaSession`, `setPositionState`, and `setPlayBackState`; enabled the Settings toggle.
- **Player small wins:** `2x` volume boost (MediaBunny `AudioOutput` + HTML5 `<video>` Web Audio `GainNode` with `[0, 1]` media element clamping) and per-series subtitle track memory (`localStorage` per `mediaId`).
- **Verification:** `pnpm install --frozen-lockfile`, `pnpm run sync`, `pnpm run lint`, `pnpm run gql:check`, `pnpm run check`, `pnpm run build`, `node src-tauri/tests/bridge-shim.mjs`, `cargo fmt --check`, and `cargo test --lib` (61 passed, 0 failed, 5 live-network ignored) all passed.

## Immediate action — Land PR `#11`

1. Verify GitHub Actions CI status on PR `#11`.
2. Manually verify on desktop/Windows:
   - Peerless HTTP webseed playback and seeking end-to-end.
   - Live Discord Rich Presence IPC against a running Discord client (`showDetailsInRPC` on/off, playing/paused).
3. Merge PR `#11` into `master`.

## Move 1 — Phase 5 desktop polish & protocol rebrand (S/M)

1. **OS accent color:** replace the hardcoded `#ffffff` in `accentColor` (`commands.rs`) with Windows DWM (`HKCU\Software\Microsoft\Windows\DWM\ColorizationColor`), macOS `NSColor`, and Linux portal fallback.
2. **Dead / stubbed native methods:** decide on `transparency`, `setExperimentalGPU`, `updateToNewEndpoint`, `unsafeUseInternalALAPI`, and whether to drop unused `tauri-plugin-updater` now that "open release page" is confirmed (`documentation/BACKEND_PARITY_PLAN.md` §4 Phase 5).
3. **Protocol alias (`hayase://` → `anesa://`):** register `anesa://` as an alias alongside `hayase://` in a dedicated PR once OAuth redirect URIs (AniList/MAL/etc.) are coordinated.

## Move 2 — CI, supply-chain & tech-debt hardening (S/M)

From `documentation/CI_IMPROVEMENTS.md` and `documentation/ROADMAP.md` §2.D–E:

1. Clean up existing `cargo clippy` warnings and add `clippy`, `cargo audit`, and `pnpm audit` jobs to `.github/workflows/ci.yml`.
2. Add `.github/dependabot.yml` and triage the 11 Dependabot alerts reported on `master`.
3. Add initial Vitest frontend unit tests (`images.ts`, bridge shim, settings stores) and gate `.github/workflows/release.yml` on CI.
4. Tackle high-value security/debt items: OS keychain token storage (replacing `localStorage`), Kitsu auth TODO, and AniDB episode mapping offset.

## Move 3 — Shiru UX differentiators design spike (M)

From `documentation/ROADMAP.md` §2.A / §3 (M2):

1. Design a provider-neutral **dub/sub independent tracking** + **Prefer Dubs** model across AniList, MAL, Kitsu, and SIMKL (and decide the dub/release feed source vs. MAL-Dubs/AniSchedule).
2. Design **release notifications** (in-app tray, OS notifications, dedupe, sub/dub/hentai filters).
3. Follow-ups after M2: multiple profiles, custom home sections + RSS, generalized file manager / manual re-identify.

## Move 4 — Product decision gate & heavy backend parity (L/XL)

1. **Phase 4 — NZB/NNTP (3–5 weeks):** decide whether Usenet is in scope before building the NZB XML/gzip parser, pooled TLS NNTP client, and yEnc decoder on top of `FileSource` (`documentation/BACKEND_PARITY_PLAN.md` §4 Phase 4).
2. **Phase 6 — Remote access (4–6 weeks, in scope):** HTTP/2 TLS server + per-install CA, mDNS, NAT-PMP/UPnP, and `abslink` protocol matching `interface/src/lib/modules/remote.ts`.
3. **Phase 7 — Casting (4–6 weeks, in scope after Phase 6):** Chromecast (mDNS/CASTV2) + DLNA (SSDP/SOAP).
4. **Phase 8 — Plugins:** remains deferred.

## Recommended order

1. Desktop smoke checks & merge PR `#11`.
2. Phase 5 polish (`accentColor` + dead native cleanup) and `anesa://` alias PR.
3. CI hardening (clippy, audits, Dependabot) in parallel with the dub/sub + notifications design spike.
4. Decide Phase 4 (NZB) vs. moving directly to Phase 6 (Remote access) and Shiru M2 features.
