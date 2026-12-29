import { get } from 'svelte/store'
import { beforeEach, describe, expect, it } from 'vitest'

import { clearWatchHistory, isFinished, mergeHistory, recordWatch, removeWatch, watchHistory, type HistoryEntry } from './watchHistory'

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
