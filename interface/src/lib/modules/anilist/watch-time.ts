export const WATCH_TIME_UNAVAILABLE = 'Unavailable'

export interface WatchTimeMedia {
  id: number
  duration?: number | null
  episodes?: number | null
}

export interface WatchTimeListEntry {
  mediaId?: number | null
  progress?: number | null
  repeat?: number | null
}

export interface WatchTimeListsData {
  MediaListCollection?: {
    user?: { id?: number | null } | null
    lists?: ReadonlyArray<{ entries?: ReadonlyArray<WatchTimeListEntry | null> | null } | null> | null
  } | null
}

export function isValidWatchTimeMinutes (minutes: unknown): minutes is number {
  return typeof minutes === 'number' && Number.isFinite(minutes) && minutes >= 0
}

export function formatWatchTime (minutes: number | null | undefined): string {
  if (!isValidWatchTimeMinutes(minutes)) return WATCH_TIME_UNAVAILABLE

  const total = Math.floor(minutes)
  if (total === 0) return '0m'

  const days = Math.floor(total / (24 * 60))
  const hours = Math.floor((total % (24 * 60)) / 60)
  const mins = total % 60
  const parts: string[] = []

  if (days > 0) parts.push(`${days}d`)
  if (hours > 0) parts.push(`${hours}h`)
  if (mins > 0) parts.push(`${mins}m`)

  return parts.join(' ')
}

export function estimateWatchTime (
  media: Pick<WatchTimeMedia, 'duration' | 'episodes'>,
  entry?: Pick<WatchTimeListEntry, 'progress' | 'repeat'> | null
): number | null {
  const progress = entry?.progress ?? 0
  const repeat = entry?.repeat ?? 0

  if (!isValidWatchTimeMinutes(progress) || !isValidWatchTimeMinutes(repeat)) return null
  if (progress === 0 && repeat === 0) return 0

  const duration = media.duration
  if (typeof duration !== 'number' || !Number.isFinite(duration) || duration <= 0) return null

  let watchedEpisodes = progress
  if (repeat > 0) {
    const episodes = media.episodes
    if (typeof episodes !== 'number' || !Number.isFinite(episodes) || episodes <= 0) return null
    watchedEpisodes += repeat * episodes
  }

  if (watchedEpisodes <= 0) return 0

  const minutes = duration * watchedEpisodes
  return Number.isFinite(minutes) && minutes >= 0 ? minutes : null
}

export function estimateWatchTimeForMedia (
  data: WatchTimeListsData | null | undefined,
  viewerId: number | null | undefined,
  media: Pick<WatchTimeMedia, 'id' | 'duration' | 'episodes'>
): number | null {
  const collection = data?.MediaListCollection
  if (!viewerId || collection?.user?.id !== viewerId || !Array.isArray(collection.lists)) return null

  let entry: WatchTimeListEntry | null | undefined
  for (const list of collection.lists) {
    for (const candidate of list?.entries ?? []) {
      if (candidate?.mediaId === media.id) {
        entry = candidate
        break
      }
    }
    if (entry) break
  }

  return estimateWatchTime(media, entry)
}
