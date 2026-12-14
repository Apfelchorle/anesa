# Dub/sub tracking, release feeds, and notifications

> Design spike for Move 4 in [`../NEXT_MOVES.md`](../NEXT_MOVES.md). The design is
> unchanged, and the first implementation slice (sub-only in-app release
> notifications) is now live. Prepared 2026-12-05; implementation status updated
> 2026-12-06 against PR #37.
>
> Related: `ROADMAP.md` §2.A (Shiru parity), `BACKEND_PARITY_PLAN.md` §7,
> `interface/src/lib/modules/watchProgress.ts`,
> `interface/src/lib/components/ui/player/player.svelte`.

## 0. Summary

Anesa currently keeps one resume position per media and picks an audio track from
`settings.audioLanguage`. Shiru-class behavior needs three things:

1. **Independent sub/dub progress** per series, even though every tracking provider
   stores a single episode number.
2. **A reliable audio classification** so the player can prefer dubs and label tracks.
3. **Release feeds + notifications** for new sub/dub episodes, with filtering and
   dedupe.

This document defines the data model, the provider conflict policy, the audio
classification rules, the feed-source decision, the notification model, and a six-PR
implementation breakdown.

## 1. Current state

| Area | What exists | Gap |
|---|---|---|
| Resume progress | `watchProgress.ts`: `{ episode, currentTime, safeduration }` per media id in `localStorage` | One value; no audio dimension |
| Audio selection | `player.svelte` `checkAudio`/`selectAudio`: match `settings.audioLanguage`, fall back to `jpn` | No `Prefer Dubs`; raw track labels |
| Track metadata | `native.tracks()` returns `{ number, language, type, name, default, forced }`; webview `video.audioTracks` adds `id`/`label` | No sub/dub classification |
| Providers | AniList (urql), MAL, Kitsu, SIMKL, local; each stores one progress integer | No per-audio storage anywhere |
| Air dates | AniList `airingSchedule` queries on the home page | Feed derives the latest weekly episode from `nextAiringEpisode`; no per-media cache |
| Notifications | Sub-only in-app center: persisted read state, dedupe, 15-minute foreground poll, bell badge | No OS notifications, batching, filters, tray badge, or dub feed |
| Extensions | Manifest already declares `media: 'sub' | 'dub' | 'both'` | Not connected to tracking |

## 2. Data model

```ts
export type AudioKind = 'sub' | 'dub'

export interface AudioProgressEntry {
  episode: number
  updatedAt: number
  /** Last episode successfully written to the active provider. */
  syncedEpisode?: number
}

/** mediaId -> per-audio progress. Both entries are kept locally. */
export type AudioProgress = Record<number, Partial<Record<AudioKind, AudioProgressEntry>>>

export interface SeriesPreference {
  /** `auto` follows the global Prefer Dubs setting. */
  preferredAudio: 'auto' | 'sub' | 'dub'
}

export interface ReleaseEvent {
  mediaId: number
  episode: number
  audio: AudioKind
  airAt: number
  source: 'anilist' | 'mal-dubs' | 'anisched' | 'first-party'
}

export interface AppNotification {
  /** Dedupe key: `${mediaId}:${episode}:${audio}`. */
  id: string
  mediaId: number
  episode: number
  audio: AudioKind
  title: string
  image?: string
  createdAt: number
  readAt?: number
}
```

Persisted keys (all `localStorage` unless size forces IndexedDB):

- `audioProgress` — `AudioProgress`
- `seriesPreferences` — `Record<number, SeriesPreference>`
- `releaseFeedCache` — `Record<string, ReleaseEvent>` plus `fetchedAt`
- `notifications` — `AppNotification[]` (bounded, e.g. 500)

**Keep `watchProgress` unchanged.** It stores the resume position
(`currentTime`/`safeduration`), which is a different concern from episode progress.
`audioProgress` records which episode was finished on which audio.

**Migration**: existing `watchProgress` entries seed `audioProgress[mediaId].sub`
with `{ episode, updatedAt: Date.now() }`, because the audio of past plays is
unknown and sub is the safe default. A future play on dub starts the dub entry. The
provider sync (§3) reconciles the rest.

## 3. Progress semantics and provider sync

### 3.1 Local rules

- Completing an episode writes to the **active audio** entry only.
- The player shows the active audio's episode; the library can show both.
- Progress is monotonic per audio entry unless the user explicitly resets/rewatches.
- A series preference (`sub`/`dub`/`auto`) decides which audio is active by default
  (§4).

### 3.2 Provider rules

Every provider stores one number, so Anesa must derive it:

```
effectiveEpisode = max(sub.episode, dub.episode)
```

Policy:

1. **Never regress a provider entry.** Read the provider value before writing, or
   compare against `syncedEpisode`, and write only if `effectiveEpisode` is greater.
2. **Provider → local on read.** If the provider episode is greater than both local
   entries, assign it to the preferred audio (`sub` when `auto`) as
   `{ episode, updatedAt: now, syncedEpisode: provider }` and leave the other entry
   untouched. The provider cannot say which audio it was.
3. **Status transitions** follow the provider's own rules: first episode →
   watching, final episode → completed only when the total episode count is known
   and reached. Never mark completed from an unknown total.
4. **Rewatch/reset** is explicit user action; never reset a provider implicitly.
5. **Offline writes** go to a persisted queue (`{ provider, mediaId, episode }`) and
   retry with backoff. Writes are idempotent (same target episode is a no-op).
6. **Cross-device conflicts** resolve by monotonic max. Divergence is logged, not
   silently overwritten downward.

### 3.3 Provider adapter

```ts
export interface ProviderProgress {
  episode: number
  status?: 'current' | 'completed' | 'paused' | 'dropped' | 'planning'
}

export interface TrackingProvider {
  id: 'anilist' | 'mal' | 'kitsu' | 'simkl' | 'local'
  read(mediaId: number): Promise<ProviderProgress | undefined>
  write(mediaId: number, progress: number, status?: ProviderProgress['status']): Promise<void>
}
```

Adapters wrap the existing auth modules (`auth/mal.ts`, `auth/kitsu.ts`,
`auth/simkl.ts`, AniList urql client). AniList ships first; the others follow the same
interface.

## 4. Audio classification and Prefer Dubs

### 4.1 Classification

```ts
export type AudioClassification = 'sub' | 'dub' | 'unknown'

export function classifyAudioTrack (track: {
  language?: string
  name?: string
  default?: boolean
}): AudioClassification
```

Rules, in order:

1. Normalize the language (`jpn`/`ja`/`japanese` → original; `eng`/`en` → English;
   `spa`, `por`, `fre`, `ger`, etc. → non-original).
2. Original language → `sub` (it is the original audio, not a dub).
3. Any other language → `dub`.
4. If the language is missing, use the track name/title: `/dub|english|castilian|
   latino|multi/i` → `dub`; explicit `japanese|original` → `sub`.
5. Unknown stays `unknown` and is treated as `sub` for preference purposes, with a
   neutral label.

### 4.2 Player precedence

`selectAudioTrack(tracks, preference, settings)`:

1. Explicit per-series choice (`SeriesPreference` ≠ `auto`).
2. `settings.preferDubs` → first `dub` track.
3. `settings.audioLanguage` match.
4. Original-language track (`jpn`/`ja`).
5. First track.

### 4.3 Labels

Render `"English dub"`, `"Japanese (original)"`, `"Spanish dub"` from language +
classification + track name. Fall back to the raw label when metadata is missing.

### 4.4 Settings

Add to `settings/defaults.ts`:

```ts
preferDubs: false
```

Expose a switch in playback settings. Per-series overrides live in the player track
menu and are stored in `seriesPreferences`.

## 5. Release feeds

### 5.1 Source comparison

| Source | Sub | Dub | License/maintenance | Verdict |
|---|---|---|---|---|
| AniList airing schedule | Yes | No | Official API, already integrated | Use for sub |
| MAL-Dubs / AniSchedule | No | Yes | Community datasets; unclear license; mirroring burden | Adapter only after license review |
| First-party | Yes | Yes | Highest cost; needs curation | Defer |

### 5.2 Decision

Ship **sub notifications with AniList** first, behind a `ReleaseFeed` adapter:

```ts
export interface ReleaseFeed {
  id: ReleaseEvent['source']
  audio: AudioKind
  fetch (mediaIds: number[]): Promise<ReleaseEvent[]>
}
```

Do **not** mirror unlicensed dub datasets. Dub notifications stay disabled until a
source with a clear license is confirmed or a first-party feed is funded. The
adapter interface means adding one later is a single implementation.

### 5.3 Cache and refresh

- Cache `ReleaseEvent`s per `mediaId:episode:audio`; TTL 6 h for upcoming events,
  24 h for past ones.
- Fetch only series the user follows/watches (list status + local library), never
  the whole catalogue.
- Poll every 15 min while the app runs; jitter; honor `429`/`Retry-After`; fall back
  to cache when offline.
- Store `fetchedAt` per feed to avoid stampedes across windows.

## 6. Notifications

### 6.1 Model

- Dedupe key `mediaId:episode:audio`; one notification per key.
- Skip if the episode is already watched (local `audioProgress` or provider state).
- Batch per media per poll: "3 new episodes" instead of three separate entries.
- Filters: list status, sub/dub, hentai visibility (respects `showHentai`), unread.

### 6.2 In-app center (first slice shipped)

Implemented in `interface/src/lib/modules/notifications.ts` and
`interface/src/lib/components/ui/sidebar/NotificationCenter.svelte`:

- Bell + unread count in the sidebar; panel with mark-one-read, mark-all-read, clear.
- Persisted read state; history bounded to 200 entries.
- Dedupe key `mediaId:episode:sub`; merging keeps the original `createdAt` and
  `readAt`.
- Latest weekly episode derived from `nextAiringEpisode` (previous episode while the
  next is upcoming; the announced episode when its air time has passed).
- 15-minute foreground poll, visibility refresh, offline guard, and
  `settings.releaseNotifications` toggle.
- Unit tests for generation, skips, dedupe/read-state merge, and read/clear actions.

Still missing: list-status/sub-dub/hentai filters, batching, tray badge, and a
per-media airing-schedule cache for irregular schedules.

### 6.3 OS notifications

- Add `tauri-plugin-notification` to `src-tauri/Cargo.toml` and its capability.
- Request permission only when the user enables notifications.
- Click focuses the window and navigates through the existing
  `native://navigate` event.
- Quiet hours and per-type toggles.

### 6.4 Background delivery

Start **foreground-only**: poll while the app runs, pause when offline. If background
delivery is required later, add a Rust scheduler with persisted state; do not poll
from a hidden webview.

## 7. Implementation breakdown

| PR | Scope | Est. | Status |
|---|---|---|---|
| A | `audioProgress` store, migration, tests | 1–2 d | Not started |
| B | Track classification, labels, `preferDubs`, per-series preference | 1–2 d | Not started |
| C | `TrackingProvider` adapters + conflict/sync policy | 2–3 d | Not started |
| D | Release-feed adapter, AniList sub feed, cache | 2–3 d | Partial: direct list-cache feed shipped; no adapter/cache |
| E | Notification center + OS notifications | 3–4 d | Partial: in-app center shipped; OS notifications missing |
| F | Filters, tray badge, dedupe/batching polish, tests | 1–2 d | Partial: dedupe/read-state tests shipped; filters/tray/batching missing |

File touchpoints:

- `interface/src/lib/modules/watchProgress.ts` (or a sibling `audioProgress.ts`)
- `interface/src/lib/modules/settings/defaults.ts`
- `interface/src/lib/components/ui/player/player.svelte`
- `interface/src/lib/modules/auth/*`
- `interface/src/lib/modules/anilist/queries.ts`
- `src-tauri/Cargo.toml` (notification plugin)
- `interface/src/lib/modules/notifications.ts`
- `interface/src/lib/modules/notifications.test.ts`
- `interface/src/lib/components/ui/sidebar/NotificationCenter.svelte`
- `interface/src/lib/components/ui/sidebar/sidebarlist.svelte`
- `interface/src/routes/app/+layout.svelte`

## 8. Testing

- Unit: classification (language/name variants), player precedence, conflict policy
  (provider higher/lower/equal), dedupe, migration.
- Provider mocks for read/write/regression/offline retry.
- Feed fixtures: upcoming, past, duplicate, rate-limited, offline.
- Shipped tests: `notifications.test.ts` covers aired/upcoming derivation, watched
  skips, dedupe with preserved read state, and mark-one/all/clear.
- Vitest is already wired, so the remaining tests land as normal unit tests.
- Manual: multi-audio MKV, dub-only series, provider round-trip, permission denied,
  offline → online.

## 9. Risks

- **Provider model mismatch**: users may see a jump when the other audio catches up.
  The UI must explain that providers store one combined number.
- **Dub data licensing**: the main blocker for dub notifications.
- **Track metadata quality**: missing languages make classification heuristic.
- **Storage growth**: bound notifications; the shipped store is capped at 200. Move to
  IndexedDB if the limit grows.
- **Feed accuracy**: deriving the previous weekly episode from `nextAiringEpisode`
  misses irregular multi-episode schedules; add a cached per-media airing schedule.
- **Rate limits**: AniList and provider APIs; cache aggressively.
- **Platform notification differences**: Windows/macOS/Linux permission and click
  behavior vary; test all three.

## 10. Open decisions

1. **Dub feed source** — blocked on licensing; sub-only v1 is the recommendation.
2. **Provider write policy** — `max(sub, dub)` (recommended) vs active audio only.
3. **OS notifications default** — in-app notifications default on
   (`releaseNotifications: true`); request OS permission only when the user enables OS
   delivery (recommended).
4. **Background notifications in v1** — no (recommended).
5. **Subtitles when dub is active** — keep the user's subtitle setting (recommended)
   rather than forcing them off.
