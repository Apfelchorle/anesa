# Anesa Improvement Roadmap (inspired by RockinChaos/Shiru)

> Companion to the existing AniList-image work. Focus: parity with Shiru's UX/perf/security
> while keeping Anesa's Tauri 2 + Rust backend strengths.

## 0. Vision

Anesa is already a capable desktop anime client (torrent streaming, multi-tracker, embedded
subtitles, W2G, IRC). Shiru's differentiator is **speed, control, and a seamless viewing
experience** with first-class **dub/sub tracking, notifications, keybindings, profiles, and
mobile**. The roadmap below closes those gaps without sacrificing Anesa's Rust-native
performance.

## 1. Feature parity snapshot (Shiru → Anesa)

| Shiru feature | Anesa status | Action |
|---|---|---|
| AniList/MAL integration | ✅ AniList/Kitsu/MAL/SIMKL | deepen: filters, list editor, relations, trailers |
| Dub/sub independent tracking | ❌ not present | **new** |
| Prefer Dubs setting | ❌ | **new** |
| Real-time release notifications (sub/dub/hentai) | ❌ none | **new** (in-app tray + OS) |
| Softcoded/external subtitles (VTT/SSA/ASS/SUB/TXT) | ⚠️ ASS/SSA via JASSUB; embedded only | extend external + per-series memory + CJK fallback |
| Extension system | ⚠️ exists, storage marked TODO | harden + docs |
| Mobile (Android) | ❌ desktop only | evaluate (Capacitor or Tauri mobile) |
| Customizable keybindings (drag-drop) | ❌ fixed keys | **new** |
| Offline support | ⚠️ partial (library persisted) | formalize offline mode |
| Multiple profiles + cross-profile sync | ❌ single profile | **new** |
| Discord Rich Presence | ⚠️ media session only | implement DRP |
| Image search (identify anime by picture) | ❌ | **new** (trace.moe already proxied) |
| Customizable home page (user sections) | ⚠️ basic home | builder UI |
| "Sequels/stories you missed" | ❌ | **new** |
| Filler/recap detection + skip prompt | ❌ | **new** |
| Autoplay next episode | ⚠️ not evident | **new** |
| Multi-audio track labels | ⚠️ basic | improve |
| PiP + miniplayer (drag/resize/auto-hide) | ⚠️ PiP yes; miniplayer no | **new** |
| Volume boost >100% | ❌ | **new** |
| External player | ⚠️ spawn player only | integrate mpv/vlc |
| Built-in file manager + manual correction | ⚠️ torrent library only | generalize |
| Thumbnail generation for scrubbing | ❌ | **new** (media-bunny) |
| Chapter-aware seekbar | ⚠️ chapters listed | seekbar UI |
| Notification filtering by list status | n/a | with notifications |

## 2. Roadmap by area

### A. UI/UX
- **A1. Keybindings editor** (drag-drop, persisted per profile). Default table from Shiru. Files: `interface/src/lib/modules/keybinds` (new), `settings`.
- **A2. Notifications center** (in-app tray, OS notifications, filter by list status, auto-mark read, delayed/batch). Files: `src-tauri/src/notifications.rs` (new), `interface/src/lib/components/ui/notifications`.
- **A3. Multiple profiles** (separate library/settings/lists, cross-profile sync while watching). Files: `settings.rs`, `torrent/library`, `urql-client`.
- **A4. Customizable home page** (user-built sections by genre/tag/query; "sequels/stories you missed"). Files: `routes/app/home`, new section builder.
- **A5. Miniplayer** (drag/resize/auto-hide on pause) + **volume boost** + **volume limit toggle**.
- **A6. Filler/recap skip prompt** + **autoplay next** + **next/prev episode** shortcuts.
- **A7. Image search** (trace.moe) entry point in search modal.
- **A8. File manager** (view all files, correct misidentified series/episode). Reuse torrent library cells.
- **A9. Discord Rich Presence** (title/episode/progress/paused/browsing). New Rust module using `discord-rich-presence`.
- **A10. Accessibility & theming** (accent color already; add reduced-motion, high-contrast, font scale).

### B. Performance
- **B1. Image loading** (in progress): direct-first + proxy fallback + blob cache. Add LRU eviction, decode off-main-thread, prefetch next page.
- **B2. Torrent streaming**: HTTP Range already; add read-ahead buffer tuning, avoid full-file pass for subtitles when not needed, lazy EBML parse.
- **B3. Subtitle rendering**: JASSUB worker pool, font caching, CJK fallback (Noto Sans), track memory per series.
- **B4. Frontend**: virtualize long lists (schedule, library, search), debounce search, avoid re-render of cards, use `content-visibility`.
- **B5. Startup**: lazy-load heavy modules (player, torrent), splash screen between profile switch/reload (Shiru pattern).
- **B6. Caching**: HTTP cache headers for proxy responses, disk cache for images/metadata, stale-while-revalidate.
- **B7. Memory**: revoke blob URLs (done), bound caches, avoid leaks in Svelte stores.

### C. Security
- **C1. Proxy allowlist hardening** (done partially). Audit `ALLOWED_PROXY_HOSTS`, enforce HTTPS, size limits, no SSRF (already). Add rate limiting per host.
- **C2. CSP tightening** in `tauri.conf.json` (remove `'unsafe-inline'` where possible, hash scripts). Already hash-based in vite; align tauri CSP.
- **C3. Command surface audit**: many `torrent_*` commands; validate inputs, prevent path traversal in download dir, sanitize file names.
- **C4. Extension security**: validate manifests, sandbox JS, permission model, no arbitrary `eval`. Storage TODO at `extensions/storage.ts:352` (change to false).
- **C5. Auth token storage**: move from localStorage to OS keychain (Tauri `keyring`/`tauri-plugin-stronghold`). Avoid XSS token theft.
- **C6. Dependency audit**: `cargo audit`, `pnpm audit`, update vulnerable crates (10 vulns reported by GitHub).
- **C7. Update channel**: updater disabled; verify signatures when enabled (pubkey empty).
- **C8. Navigation guard**: already strict; ensure deep links validated (`protocol.rs`).

### D. Bug fixes (from TODOs / code)
- **D1. Accent color** OS detection (`commands.rs:307` TODO).
- **D2. AniDB episode mapping** (resolver.ts:244) — offset handling for episode 0.
- **D3. Kitsu auth** (`kitsu.ts:475` "doesnt work").
- **D4. urql customlists** (`urql-client.ts:306`).
- **D5. Extension storage flag** (`storage.ts:352`).
- **D6. Debug stub removal** (`patches/debug.ts` XXX).
- **D7. Mediahandler inefficiency** (mediahandler.svelte:103 "inefficient but safe").
- **D8. Table media missing data** (table.svelte:136).
- **D9. Profile shadow TODO** (Shadow.svelte:65).
- **D10. Auth isIOS checks** (authorize/+page.svelte:14).
- **D11. svelte-check** 5 pre-existing errors (urql-client, idle, update) — fix.
- **D12. ESLint** clean (already clean on changed files).

### E. New features (high value)
- **E1. Notifications** (as above).
- **E2. Dub/sub tracking + prefer dubs**.
- **E3. Profiles**.
- **E4. Keybindings editor**.
- **E5. Image search** (trace.moe).
- **E6. Home page builder**.
- **E7. Thumbnail generation + chapter seekbar**.
- **E8. Filler/recap skip**.
- **E9. Autoplay next**.
- **E10. Volume boost + miniplayer**.
- **E11. Discord Rich Presence**.
- **E12. Offline mode** (library/history/media resolving offline).
- **E13. Mobile (Android)** — evaluate Tauri mobile vs Capacitor; Shiru uses Capacitor. Anesa is Tauri; Tauri mobile is experimental. Decide later.

### F. Poorly implemented features / tech debt
- **F1. Extension worker proxy list** sync with Rust (manual; automate check).
- **F2. `native.ts` dummy vs Tauri** (browser fallbacks). Clean up `isApp` truthiness.
- **F3. Settings persistence** (localStorage + backend). Unify.
- **F4. Error handling**: many `unwrap()` in Rust streaming; convert to `Result` + logging.
- **F5. Tests**: add frontend unit tests (none currently), Rust integration tests for commands.
- **F6. CI**: cargo test + pnpm check + lint + build; add fmt/clippy gate.
- **F7. Docs**: update ARCHITECTURE/FILES after changes.
- **F8. License**: BUSL-1.1 vs Shiru GPL-3.0; decide if open-sourcing.

## 3. Suggested milestones

**M0 (now–2 weeks): Security & stability**
- Fix svelte-check errors, dependency audit, path traversal, token storage (keychain), extension storage flag.
- Add CI gates (fmt, clippy, lint).

**M1 (2–6 weeks): Core UX parity**
- Keybindings editor, notifications center, Discord RP, miniplayer + volume boost, autoplay next, filler skip.

**M2 (6–12 weeks): Tracking & library**
- Dub/sub tracking + prefer dubs, profiles + cross-sync, home page builder, image search, file manager.

**M3 (12–20 weeks): Media experience**
- Thumbnail generation, chapter seekbar, external subtitle memory + CJK fallback, offline mode.

**M4 (20+ weeks): Platform expansion**
- Mobile evaluation (Tauri mobile or Capacitor), accessibility, theming.

## 4. Risks & open questions

- Mobile: Tauri mobile is immature; Shiru uses Capacitor. Evaluate before committing.
- License: BUSL-1.1 vs GPL. If we want community extensions like Shiru, consider GPL.
- Cloudflare image challenge: in progress; captcha-verify branch is the current approach.
- Performance: JASSUB + EBML extraction may need profiling on low-end machines.
- Data migration: profiles require migrating single-profile data.

## 5. Immediate next actions (pick 3)

1. Fix the 5 pre-existing `svelte-check` errors (urql-client, idle, update).
2. Run `cargo audit` + `pnpm audit` and triage.
3. Implement keybindings editor (highest UX impact, self-contained).

---
*Generated as a planning document. No code changes made.*
