# Anesa Improvement Roadmap (inspired by RockinChaos/Shiru)

> Last verified: 2026-12-04 against interface `6.5.68` (`feat/anesa-parity-webseed-discord`: Phase 3 HTTP webseeds + Discord RPC + volume boost + subtitle memory).
>
> Companion to [`BACKEND_PARITY_PLAN.md`](BACKEND_PARITY_PLAN.md). Focus: finish the
> remaining backend gaps, then adopt Shiru's UX differentiators. Shiru is GPL-3.0 and
> Anesa is BUSL-1.1: use Shiru as a behavior reference, not a code source.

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
| Dub/sub independent tracking | ❌ | **Highest differentiator.** Design a provider-neutral progress model first |
| Prefer Dubs setting | ❌ | Pair with dub/sub tracking |
| Dub schedule / release feeds | ❌ | Pair with notifications |
| Real-time release notifications (sub/dub/hentai) | ❌ | In-app tray + OS notifications + filtering |
| External subtitles (VTT/SSA/ASS/SUB/TXT) | ✅ | — |
| CJK/Noto font fallback + subtitle delay | ✅ | — |
| Per-series subtitle memory | ✅ | Persisted per `mediaId` in `localStorage` |
| Extension system | ✅ | Plugin host is a separate, deferred feature |
| Chrome-style plugins | 🚫 deferred | Phase 8 in the backend plan |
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
| Notification filtering by list status | n/a | With notifications |

## 2. Remaining work by area

### A. Shiru parity (UX)

- **A1. Dub/sub tracking + Prefer Dubs + audio labels.** Must work for AniList,
  Kitsu, MAL, and SIMKL. Decide whether to mirror the MAL-Dubs/AniSchedule data or
  build a first-party source before implementing.
- **A2. Notifications + release feeds.** In-app tray, OS notifications, batching,
  dedupe, read state, and filters for sub/dub/hentai.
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
- **Phase 6:** Remote access.
- **Phase 7:** Casting.
- **Phase 8:** Plugins (deferred).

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
- **D6. Dependency audit:** `cargo audit` + `pnpm audit` in CI.
- **D7. Updates:** keep "open release page" until a signed updater is implemented.
- **D8. Navigation guard:** already strict; keep deep links validated.

### E. Known bugs / tech debt

- Accent color OS detection (`accentColor`) — implemented in Phase 5.
- Kitsu auth TODO (`auth/kitsu.ts:475`).
- AniDB episode mapping offset (`player/resolver.ts:244`).
- urql custom lists TODO (`anilist/urql-client.ts:306`).
- Extension storage flag (`extensions/storage.ts:352`).
- `mediahandler.svelte` full-file read is inefficient but safe.
- Frontend unit tests are still missing.
- Clippy and dependency audits are not CI gates yet.

## 3. Suggested milestones

**M0 (done): Phase 0 close-out + Phase 3**
- Phase 0: root CI, stale scaffold removal, stub labeling, `Cargo.lock`, docs refresh — done.
- Phase 3: HTTP webseeds (`FileSource`/`SourceReader`/`HttpSource`) — implemented.

**M1: visible wins (mostly done)**
- Discord Rich Presence, volume boost (`2×`), per-series subtitle memory — implemented.
- Dub/sub data-source design spike — done; see [`DUB_SUB_NOTIFICATIONS.md`](DUB_SUB_NOTIFICATIONS.md) for the model and six-PR breakdown.

**M2: tracking + notifications**
- Dub/sub tracking, Prefer Dubs, release feeds, notification center.

**M3: library + personalization**
- Profiles, custom home sections/RSS, file manager, offline mode.

**M4: platform expansion**
- Mobile/TV evaluation, accessibility, theming polish.

## 4. Risks & open questions

- **License:** Shiru is GPL-3.0; Anesa is BUSL-1.1. Do not copy code/assets without a
  deliberate relicense decision.
- **Dub data:** MAL-Dubs and AniSchedule are external datasets. Mirroring them has
  maintenance and licensing implications; a first-party source is more work.
- **Provider neutrality:** any progress/notification model must not assume AniList.
- **Rebrand:** `hayase://` is tied to OAuth redirect URIs and protocol registration;
  handle it in a dedicated PR with a compatibility alias.
- **Mobile:** Tauri mobile is still immature compared with Shiru's Capacitor app.
- **Data migration:** profiles and per-series state need a migration path.

## 5. Immediate next actions

1. Manually verify peerless HTTP webseed play/seek, Discord IPC, and OS accent color on desktop.
2. Clean up dead/decision native methods (`transparency`, `setExperimentalGPU`, `updateToNewEndpoint`, `unsafeUseInternalALAPI`) and CI/security hardening (`clippy`, audits, Dependabot).
3. Provider-neutral dub/sub + notification design spike (and Phase 4 NZB decision gate).
