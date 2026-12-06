# Anesa Improvement Roadmap (inspired by RockinChaos/Shiru)

> Last verified: 2026-12-06 against PR #37 (`fix/issue-36-tailwind-v4-ui`) and the
> published `v6.5.68` release. Release assets were checked on GitHub: Linux
> (`.deb`/AppImage/`.rpm`), Windows (NSIS/`.msi`), and macOS x64/arm64
> (`.dmg`/`.app.tar.gz`) are all present.
>
> Companion to [`BACKEND_PARITY_PLAN.md`](BACKEND_PARITY_PLAN.md). Focus: finish the
> remaining backend gaps, then adopt Shiru's UX differentiators. Shiru is GPL-3.0 and
> Anesa is BUSL-1.1: use Shiru as a behavior reference, not a code source.
>
> **Ordering decision (2026-12-06):** Phase 9 (cleanup and security) is prioritized
> ahead of Phase 8 (plugins). Plugins stay deferred until the rest of the app is done.

## 0. Vision

Anesa is a capable desktop anime client: torrent streaming, multi-tracker support,
embedded and external subtitles, Watch Together, IRC, and a native Rust backend.
Shiru's differentiator is **speed, control, and a seamless viewing experience** with
first-class **dub/sub tracking, release notifications, profiles, and mobile**. This
roadmap closes the gaps that remain after the 6.5.65 frontend sync without sacrificing
Anesa's provider-neutral tracking model or its Rust-native backend.

## 1. Feature parity snapshot (Shiru → Anesa)

Legend: ✅ implemented · ⚠️ partial · ❌ missing · 🚫 deferred.

| Shiru feature | Anesa status | Next action |
|---|---|---|
| AniList/MAL/Kitsu/SIMKL integration | ⚠️ AniList/MAL/SIMKL solid; Kitsu auth TODO | Keep provider-neutral APIs |
| Dub/sub independent tracking | ❌ design done, not implemented | **Highest differentiator.** Start M2 slice A |
| Prefer Dubs setting | ❌ | Pair with dub/sub tracking (M2 slice B) |
| Dub schedule / release feeds | ⚠️ sub-only AniList feed shipped; no dub dates | Add a licensed dub source behind an adapter |
| Real-time release notifications (sub/dub/hentai) | ⚠️ in-app sub notification center shipped | Add OS notifications, batching, filters, dub |
| External subtitles (VTT/SSA/ASS/SUB/TXT) | ✅ | — |
| CJK/Noto font fallback + subtitle delay | ✅ | — |
| Per-series subtitle memory | ✅ | Persisted per `mediaId` in `localStorage` |
| Extension system | ✅ | Plugin host is a separate, deferred feature |
| Chrome-style plugins | 🚫 deferred (Phase 8) | Do not start before Phase 9 |
| Mobile (Android/TV) | ❌ desktop only | Evaluate after desktop parity |
| Drag-and-drop keybind editor | ✅ in-player | Optional: expose from Settings |
| Offline support | ⚠️ metadata cache only | No offline media/library mode yet |
| Multiple profiles | ❌ | Large; touches settings, auth, caches, library |
| Discord Rich Presence | ✅ | `src-tauri/src/discord.rs` wired to `toggleDiscordDetails` & media session |
| Image search (trace.moe) | ✅ search page | — |
| Customizable home page | ❌ hardcoded sections | Home builder + RSS feeds |
| "Sequels You Missed" | ✅ | — |
| Filler/recap detection + skip | ✅ | — |
| Autoplay next episode | ✅ | — |
| Multi-audio track labels | ⚠️ basic | Improve labels with dub/sub tracking |
| PiP + miniplayer (drag/hide) | ✅ | — |
| Volume boost >100% | ✅ | Web Audio gain up to 2× (HTML5 `<video>` + MediaBunny) |
| External player | ✅ mpv/VLC spawn | — |
| Built-in file manager + manual re-identify | ⚠️ torrent library only | Generalize the library view |
| Thumbnail scrubbing | ✅ | — |
| Chapter-aware seekbar | ✅ | — |
| Notification filtering by list status | ❌ | Next M2 notification slice |
| Chromecast playback | ⚠️ discovery + play/stop | No pause/seek/status/volume, metadata, or subtitles |
| DLNA playback | ❌ | Phase 7 remainder |

## 2. Remaining work by area

### A. Shiru parity (UX)

- **A1. Dub/sub tracking + Prefer Dubs + audio labels.** Must work for AniList,
  Kitsu, MAL, and SIMKL. The provider-neutral model and conflict policy are designed
  in [`DUB_SUB_NOTIFICATIONS.md`](DUB_SUB_NOTIFICATIONS.md); implementation has not
  started. This is M2 slice A/B.
- **A2. Notifications + release feeds.** Sub-only in-app release notifications are
  implemented (bell + unread badge, read state, dedupe, 15-minute foreground poll,
  `releaseNotifications` setting). OS notifications, batching, list-status filters,
  dub dates, and tray badges remain.
- **A3. Multiple profiles.** Separate settings, caches, library, and list state;
  migrate the single-profile data.
- **A4. Custom home sections + RSS.** User-built sections and release detection.
- **A5. Small wins.** Volume boost above 100% (up to 2×) and per-series subtitle memory — implemented.
- **A6. File manager / manual re-identify.** Reuse torrent library cells.
- **A7. Discord Rich Presence.** Backend module (`src-tauri/src/discord.rs`) using `discord-rich-presence` — implemented.

### B. Backend parity (see the backend plan for detail)

- **Phase 3:** HTTP webseeds (`FileSource`/`SourceReader` overlay, Range requests) — implemented.
- **Phase 4:** NZB/NNTP — **product decision required** now that Phase 3 is in place.
- **Phase 5:** Discord RPC, native OS accent color, updater cleanup (done); dead/decision native method cleanup remaining.
- **Phase 6:** Remote access — protocol/TLS/discovery/server core landed; CA install UX and remote casting callbacks remain.
- **Phase 7:** Casting — Chromecast mDNS discovery, CASTV2 launch/load/close, Tauri commands, bridge, and player wiring landed. Pause/seek/status, metadata/tracks/subtitles, and DLNA remain.
- **Phase 8:** Plugins — **deferred**, after Phase 9.
- **Phase 9:** Cleanup and security — **next backend priority**. Audits, bridge contract tests, URL/path/hash validation, and path-traversal/SSRF tests exist; `AppError`, keychain token storage, and broader hardening remain.

### C. Performance

- **C1. Images:** LRU eviction, decode off the main thread, prefetch next page.
- **C2. Torrent streaming:** read-ahead tuning, lazy EBML parse, avoid full-file
  passes for subtitles when not needed.
- **C3. Subtitles:** JASSUB worker pool, font caching.
- **C4. Frontend:** virtualize long lists, debounce search, reduce card re-renders.
- **C5. Startup:** lazy-load player/torrent modules, splash between profile switches.
- **C6. Caching:** HTTP cache headers, disk cache for images/metadata.
- **C7. Memory:** revoke blob URLs, bound caches, audit Svelte store leaks.

### D. Security

- **D1. Proxy allowlist:** audit hosts, enforce HTTPS, size limits, per-host rate limits.
- **D2. CSP:** tighten `tauri.conf.json` where the webview allows it.
- **D3. Command surface:** keep validating every user-controlled path/hash/URL.
- **D4. Extension security:** manifest validation, sandboxing, permission model.
- **D5. Auth tokens:** move from localStorage to the OS keychain.
- **D6. Dependency audit:** `cargo audit` + `pnpm audit` in CI (non-blocking until the
  existing advisories are triaged).
- **D7. Updates:** keep "open release page" until a signed updater is implemented.
- **D8. Navigation guard:** already strict; keep deep links validated.

### E. Known bugs / tech debt

- Tailwind v3 → v4 migration caused regressions in hover variants, placeholders,
  cursors, `outline-none`, spacing utilities, and transforms. Fixed on PR #37; keep
  `pnpm run check`, lint, unit tests, and the production build as the merge gate.
- Accent color OS detection (`accentColor`) — implemented in Phase 5.
- Kitsu auth TODO (`auth/kitsu.ts:475`).
- AniDB episode mapping offset (`player/resolver.ts:244`).
- urql custom lists TODO (`anilist/urql-client.ts:306`).
- Extension storage flag (`extensions/storage.ts:352`).
- `mediahandler.svelte` full-file read is inefficient but safe.
- Frontend unit tests exist but cover only images, watch progress, and release
  notifications; expand around M2 and casting.
- Clippy is a blocking CI gate; `cargo audit`/`pnpm audit` run non-blocking until the
  existing advisories are triaged.
- `AppError` and keychain-backed auth tokens remain open Phase 9 items.

## 3. Suggested milestones

**M0 (done): Phase 0 close-out + Phase 3**
- Phase 0: root CI, stale scaffold removal, stub labeling, `Cargo.lock`, docs refresh — done.
- Phase 3: HTTP webseeds (`FileSource`/`SourceReader`/`HttpSource`) — implemented.

**M1 (done): visible wins**
- Discord Rich Presence, volume boost (`2×`), per-series subtitle memory — implemented.
- Dub/sub data-source design spike — done; see [`DUB_SUB_NOTIFICATIONS.md`](DUB_SUB_NOTIFICATIONS.md).

**M2 (in progress): tracking + notifications**
- ✅ Sub-only AniList release feed and in-app notification center (bell, unread badge,
  read state, dedupe, 15-minute foreground poll, settings toggle).
- ⬜ `audioProgress` store + migration, track classification, Prefer Dubs, per-series
  audio preference.
- ⬜ Provider adapters and conflict/sync policy.
- ⬜ OS notifications, batching, list-status filters, tray badge.
- ⬜ Licensed dub feed adapter (AniList has no dub dates).

**M3: library + personalization**
- Profiles, custom home sections/RSS, file manager, offline mode.

**M4: platform expansion**
- Mobile/TV evaluation, accessibility, theming polish.

**Cross-cutting order:** Phase 9 hardening → remaining M2 slices → Phase 4 decision
gate → Phase 6/7 completion. **Phase 8 stays deferred** until that work is done.

## 4. Risks & open questions

- **License:** Shiru is GPL-3.0; Anesa is BUSL-1.1. Do not copy code/assets without a
  deliberate relicense decision.
- **Dub data:** MAL-Dubs and AniSchedule are external datasets. Mirroring them has
  maintenance and licensing implications; a first-party source is more work. Ship
  sub-only notifications until a licensed dub source is confirmed.
- **Provider neutrality:** any progress/notification model must not assume AniList.
- **Release-feed accuracy:** the shipped feed derives the latest weekly episode from
  `nextAiringEpisode`. Irregular multi-episode schedules need a per-media airing
  schedule.
- **Rebrand:** `hayase://` is tied to OAuth redirect URIs and protocol registration;
  handle it in a dedicated PR with a compatibility alias. See
  [`REBRAND_PLAN.md`](REBRAND_PLAN.md).
- **Tailwind v4:** keep v3 parity fixes covered by static checks/build; no GUI is
  available in the current environment for visual smoke tests.
- **Mobile:** Tauri mobile is still immature compared with Shiru's Capacitor app.
- **Data migration:** profiles and per-series state need a migration path.

## 5. Immediate next actions

1. Review and merge PR #37 (`fix/issue-36-tailwind-v4-ui`) when the user is ready —
   it carries the Tailwind parity fixes and the first notification-center slice.
2. Finish the M2 differentiator: `audioProgress` + track classification + Prefer
   Dubs, then provider adapters.
3. Complete Phase 9 items (`AppError`, keychain token storage, hardening tests)
   before opening any Phase 8 plugin work.
4. Resolve the Phase 4 NZB/NNTP go/no-go gate.
5. Continue the rebrand tail with the interim `Anesa` product name and keep the
   `hayase://` alias.
6. Run the manual platform matrix (Windows first) when a GUI machine is available.
