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
