import { get } from 'svelte/store'
import { beforeEach, describe, expect, it } from 'vitest'

import { clearWatchHistory, dayLabel, isFinished, matchesHistory, rowEpisode, mergeHistory, recordWatch, removeWatch, watchHistory, type HistoryEntry } from './watchHistory'

const entry = (mediaId: number, episode: number, watchedAt: number): HistoryEntry => ({ mediaId, episode, watchedAt, title: 't', cover: '', currentTime: 10, duration: 100 })

describe('watch history', () => {
  beforeEach(() => clearWatchHistory())

  it('keeps one entry per episode, newest first', () => {
    recordWatch(entry(1, 1, 1))
    recordWatch(entry(1, 2, 2))
    recordWatch(entry(1, 1, 3))
    expect(get(watchHistory).map(e => e.episode)).toEqual([1, 2])
    removeWatch(1, 1)
    expect(get(watchHistory).map(e => e.episode)).toEqual([2])
  })

  it('knows when an episode was finished', () => {
    expect(isFinished({ currentTime: 95, duration: 100 })).toBe(true)
    expect(isFinished({ currentTime: 5, duration: 0 })).toBe(false)
  })

  it('merges by time and drops activity this device already shows', () => {
    const activity = (id: number, progress: string, watchedAt: number) => ({ id, progress, watchedAt, mediaId: 1, title: 't', cover: '', status: 'watched episode' })
    const rows = mergeHistory([entry(1, 3, 5)], [activity(1, '1 - 3', 9), activity(2, '4', 7)])
    expect(rows.map(r => r.source)).toEqual(['anilist', 'local'])
  })
})

describe('history page helpers', () => {
  const now = new Date(2026, 5, 10, 12).getTime()

  it('names the recent days', () => {
    expect(dayLabel(new Date(2026, 5, 10, 0, 5).getTime(), now)).toBe('Today')
    expect(dayLabel(new Date(2026, 5, 9, 23, 55).getTime(), now)).toBe('Yesterday')
    expect(dayLabel(new Date(2026, 5, 1).getTime(), now)).not.toBe('Yesterday')
  })

  it('searches series, episode title and number', () => {
    const row = { source: 'local' as const, ...entry(1, 3, 1), title: 'Frieren' }
    expect(rowEpisode(row)).toBe(3)
    expect(matchesHistory(row, 'frie episode 3')).toBe(true)
    expect(matchesHistory(row, 'killing', 'Killing Magic')).toBe(true)
    expect(matchesHistory(row, 'naruto')).toBe(false)
  })
})
