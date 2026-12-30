import { persisted } from 'svelte-persisted-store'

/** One episode played on this device. Title and cover are kept so the list renders offline. */
export interface HistoryEntry {
  mediaId: number
  episode: number
  title: string
  cover: string
  currentTime: number
  duration: number
  watchedAt: number
}

export interface ActivityEntry {
  id: number
  mediaId: number
  title: string
  cover: string
  status: string
  progress: string | null
  watchedAt: number
}

export type HistoryRow = ({ source: 'local' } & HistoryEntry) | ({ source: 'anilist' } & ActivityEntry)

const LIMIT = 200

export const watchHistory = persisted<HistoryEntry[]>('watch-history', [])

const same = (a: HistoryEntry, mediaId: number, episode: number) => a.mediaId === mediaId && a.episode === episode

export function recordWatch (entry: HistoryEntry) {
  watchHistory.update(entries => [entry, ...entries.filter(e => !same(e, entry.mediaId, entry.episode))].slice(0, LIMIT))
}

export function removeWatch (mediaId: number, episode: number) {
  watchHistory.update(entries => entries.filter(e => !same(e, mediaId, episode)))
}

export function clearWatchHistory () {
  watchHistory.set([])
}

export function isFinished ({ currentTime, duration }: Pick<HistoryEntry, 'currentTime' | 'duration'>) {
  return duration > 0 && currentTime / duration >= 0.9
}

/**
 * Newest first. An AniList activity is left out when this device already lists the episode it ends on,
 * which is what auto-completing an episode produces.
 */
export function mergeHistory (local: HistoryEntry[], activity: ActivityEntry[]): HistoryRow[] {
  const seen = new Set(local.map(e => `${e.mediaId}:${e.episode}`))
  const remote = activity.filter(a => {
    const last = /(\d+)\s*$/.exec(a.progress ?? '')?.[1]
    return !last || !seen.has(`${a.mediaId}:${Number(last)}`)
  })
  return [
    ...local.map(e => ({ source: 'local' as const, ...e })),
    ...remote.map(a => ({ source: 'anilist' as const, ...a }))
  ].sort((a, b) => b.watchedAt - a.watchedAt)
}

const DAY = 86_400_000

const startOfDay = (time: number) => new Date(time).setHours(0, 0, 0, 0)

/** "Today", "Yesterday", or the date, as the heading over a day's entries. */
export function dayLabel (time: number, now = Date.now()) {
  // rounded, as a day is 23 or 25 hours long when the clocks change
  const days = Math.round((startOfDay(now) - startOfDay(time)) / DAY)
  if (days <= 0) return 'Today'
  if (days === 1) return 'Yesterday'
  return new Date(time).toLocaleDateString(undefined, { weekday: 'short', day: 'numeric', month: 'short', year: 'numeric' })
}

/** The episode a row is about. AniList ranges such as "1 - 4" count as the last one. */
export function rowEpisode (row: HistoryRow) {
  if (row.source === 'local') return row.episode
  const last = /(\d+)\s*$/.exec(row.progress ?? '')?.[1]
  return last ? Number(last) : undefined
}

/** Every word has to appear in the series title, the episode title or "episode N". */
export function matchesHistory (row: HistoryRow, query: string, episodeTitle = '') {
  const episode = rowEpisode(row)
  const text = `${row.title} ${episodeTitle} ${episode === undefined ? '' : `episode ${episode}`}`.toLowerCase()
  return query.toLowerCase().split(/\s+/).filter(Boolean).every(word => text.includes(word))
}
