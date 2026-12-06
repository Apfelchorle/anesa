import { derived, get } from 'svelte/store'
import { persisted } from 'svelte-persisted-store'

import { client } from './anilist'
import { UserLists } from './anilist/queries'
import { settings } from './settings'

import type { ResultOf } from 'gql.tada'

export interface ReleaseNotification {
  /** Dedupe key: `mediaId:episode:sub`. */
  id: string
  mediaId: number
  episode: number
  title: string
  image?: string
  airedAt: number
  createdAt: number
  readAt?: number
}

export interface ReleaseEntry {
  progress?: number | null
  media?: {
    id?: number | null
    title?: { userPreferred?: string | null } | null
    coverImage?: { extraLarge?: string | null } | null
    nextAiringEpisode?: {
      episode?: number | null
      airingAt?: number | null
    } | null
  } | null
}

const MAX_NOTIFICATIONS = 200
const POLL_INTERVAL = 15 * 60 * 1000
const WEEK_MS = 7 * 24 * 60 * 60 * 1000

export const notifications = persisted<ReleaseNotification[]>('releaseNotifications', [])

export const unreadNotifications = derived(notifications, list => list.filter(item => !item.readAt).length)

/**
 * Build notifications for the latest aired but still unwatched episode.
 *
 * `nextAiringEpisode` only describes the upcoming episode. When it is still in
 * the future, the previous weekly episode is the latest one on the usual
 * Saturday/Sunday schedule. If AniList has not advanced the cursor yet
 * (`airingAt <= now`), the announced episode itself has aired. This cannot model
 * irregular multi-episode weeks; a per-media airing schedule is the follow-up.
 */
export function buildReleaseNotifications (entries: ReleaseEntry[], now = Date.now()): ReleaseNotification[] {
  const fresh: ReleaseNotification[] = []

  for (const entry of entries) {
    const media = entry.media
    const next = media?.nextAiringEpisode
    if (!media?.id || !next?.episode || !next.airingAt) continue

    const airingAt = next.airingAt * 1000
    const latest = airingAt <= now
      ? { episode: next.episode, airedAt: airingAt }
      : next.episode > 1
        ? { episode: next.episode - 1, airedAt: airingAt - WEEK_MS }
        : undefined
    if (!latest) continue
    if (latest.airedAt > now) continue
    if ((entry.progress ?? 0) >= latest.episode) continue

    fresh.push({
      id: `${media.id}:${latest.episode}:sub`,
      mediaId: media.id,
      episode: latest.episode,
      title: media.title?.userPreferred ?? `Anime #${media.id}`,
      image: media.coverImage?.extraLarge ?? undefined,
      airedAt: latest.airedAt,
      createdAt: now
    })
  }

  return fresh
}

/** Merge feed items without duplicating and without losing read state. */
export function mergeNotifications (
  existing: ReleaseNotification[],
  incoming: ReleaseNotification[],
  limit = MAX_NOTIFICATIONS
): ReleaseNotification[] {
  const byId = new Map(existing.map(item => [item.id, item]))

  for (const item of incoming) {
    const previous = byId.get(item.id)
    byId.set(item.id, previous ? { ...item, createdAt: previous.createdAt, readAt: previous.readAt } : item)
  }

  return [...byId.values()]
    .sort((a, b) => b.airedAt - a.airedAt)
    .slice(0, limit)
}

export function syncReleaseNotifications (data: ResultOf<typeof UserLists> | undefined, now = Date.now()) {
  const entries = data?.MediaListCollection?.lists
    ?.flatMap(list => list?.entries ?? [])
    .filter(entry => entry?.media?.status !== 'FINISHED') ?? []

  const incoming = buildReleaseNotifications(entries as ReleaseEntry[], now)
  if (!incoming.length) return

  notifications.update(current => mergeNotifications(current, incoming))
}

export function markNotificationRead (id: string, now = Date.now()) {
  notifications.update(list => list.map(item => item.id === id && !item.readAt ? { ...item, readAt: now } : item))
}

export function markAllNotificationsRead (now = Date.now()) {
  notifications.update(list => list.map(item => item.readAt ? item : { ...item, readAt: now }))
}

export function clearNotifications () {
  notifications.set([])
}

let stopFeed: (() => void) | undefined

/**
 * Subscribe to the AniList list cache and refresh it periodically while the app
 * is open. This is intentionally foreground-only; background delivery needs a
 * native scheduler.
 */
export function startReleaseFeed () {
  if (typeof window === 'undefined' || stopFeed) return stopFeed

  let refreshing = false

  const unsub = client.userlists.subscribe(result => {
    if (!get(settings).releaseNotifications) return
    if (result?.data) syncReleaseNotifications(result.data)
  })

  const refresh = async () => {
    const id = client.client.viewer.value?.viewer?.id
    if (!id || refreshing || !navigator.onLine || !get(settings).releaseNotifications) return

    refreshing = true
    try {
      const result = await client.client.query(UserLists, { id }, { requestPolicy: 'network-only' })
      if (result.data) syncReleaseNotifications(result.data)
    } catch {
      // Offline and rate-limited refreshes keep the persisted list usable.
    } finally {
      refreshing = false
    }
  }

  const onVisibility = () => {
    if (document.visibilityState === 'visible') refresh()
  }

  const timer = window.setInterval(refresh, POLL_INTERVAL)
  document.addEventListener('visibilitychange', onVisibility)
  refresh()

  stopFeed = () => {
    unsub()
    window.clearInterval(timer)
    document.removeEventListener('visibilitychange', onVisibility)
    stopFeed = undefined
  }

  return stopFeed
}
