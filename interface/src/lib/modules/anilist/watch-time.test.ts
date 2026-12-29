import { describe, expect, it } from 'vitest'

import {
  WATCH_TIME_UNAVAILABLE,
  estimateWatchTime,
  estimateWatchTimeForMedia,
  formatWatchTime
} from './watch-time'

describe('formatWatchTime', () => {
  it('formats zero as 0m and missing values as Unavailable', () => {
    expect(formatWatchTime(0)).toBe('0m')
    expect(formatWatchTime(null)).toBe(WATCH_TIME_UNAVAILABLE)
    expect(formatWatchTime(undefined)).toBe(WATCH_TIME_UNAVAILABLE)
    expect(formatWatchTime(Number.NaN)).toBe(WATCH_TIME_UNAVAILABLE)
    expect(formatWatchTime(Number.POSITIVE_INFINITY)).toBe(WATCH_TIME_UNAVAILABLE)
    expect(formatWatchTime(-1)).toBe(WATCH_TIME_UNAVAILABLE)
  })

  it('formats hours, minutes, and days', () => {
    expect(formatWatchTime(1)).toBe('1m')
    expect(formatWatchTime(72)).toBe('1h 12m')
    expect(formatWatchTime(576)).toBe('9h 36m')
    expect(formatWatchTime(60)).toBe('1h')
    expect(formatWatchTime(1440)).toBe('1d')
    expect(formatWatchTime(1445)).toBe('1d 5m')
    expect(formatWatchTime(1500)).toBe('1d 1h')
    expect(formatWatchTime(1505)).toBe('1d 1h 5m')
  })
})

describe('estimateWatchTime', () => {
  it('counts current progress and recorded rewatches', () => {
    expect(estimateWatchTime({ duration: 24, episodes: 12 }, { progress: 3, repeat: 0 })).toBe(72)
    expect(estimateWatchTime({ duration: 24, episodes: 12 }, { progress: 12, repeat: 1 })).toBe(576)
    expect(formatWatchTime(estimateWatchTime({ duration: 24, episodes: 12 }, { progress: 12, repeat: 1 }))).toBe('9h 36m')
    expect(estimateWatchTime({ duration: 100, episodes: 1 }, { progress: 1, repeat: 0 })).toBe(100)
    expect(estimateWatchTime({ duration: 100, episodes: 1 }, { progress: 1, repeat: 1 })).toBe(200)
  })

  it('treats no entry or no logged episodes as 0m', () => {
    expect(estimateWatchTime({ duration: 24, episodes: 12 })).toBe(0)
    expect(estimateWatchTime({ duration: undefined, episodes: null })).toBe(0)
    expect(estimateWatchTime({ duration: 24, episodes: 12 }, { progress: 0, repeat: 0 })).toBe(0)
    expect(estimateWatchTime({ duration: 24, episodes: 12 }, { progress: null, repeat: null })).toBe(0)
  })

  it('requires positive runtime for watched episodes', () => {
    expect(estimateWatchTime({ duration: null, episodes: 12 }, { progress: 1, repeat: 0 })).toBeNull()
    expect(estimateWatchTime({ duration: 0, episodes: 12 }, { progress: 1, repeat: 0 })).toBeNull()
    expect(estimateWatchTime({ duration: -1, episodes: 12 }, { progress: 1, repeat: 0 })).toBeNull()
    expect(estimateWatchTime({ duration: 24, episodes: 12 }, { progress: -1, repeat: 0 })).toBeNull()
    expect(estimateWatchTime({ duration: 24, episodes: 12 }, { progress: 1, repeat: -1 })).toBeNull()
  })

  it('needs a known episode count only for rewatches', () => {
    expect(estimateWatchTime({ duration: 24, episodes: null }, { progress: 5, repeat: 0 })).toBe(120)
    expect(estimateWatchTime({ duration: 24, episodes: null }, { progress: 5, repeat: 1 })).toBeNull()
    expect(estimateWatchTime({ duration: 24, episodes: null }, { progress: 0, repeat: 1 })).toBeNull()
    expect(estimateWatchTime({ duration: 24, episodes: 0 }, { progress: 5, repeat: 1 })).toBeNull()
    expect(estimateWatchTime({ duration: 24, episodes: 12 }, { progress: 0, repeat: 1 })).toBe(288)
    expect(estimateWatchTime({ duration: 24, episodes: 12 }, { progress: 5, repeat: 1 })).toBe(408)
  })
})

describe('estimateWatchTimeForMedia', () => {
  const media = { id: 42, duration: 24, episodes: 12 }

  it('requires a matching viewer and loaded collection', () => {
    expect(estimateWatchTimeForMedia(undefined, 1, media)).toBeNull()
    expect(estimateWatchTimeForMedia({ MediaListCollection: null }, 1, media)).toBeNull()
    expect(estimateWatchTimeForMedia({ MediaListCollection: { user: { id: 2 }, lists: [] } }, 1, media)).toBeNull()
    expect(estimateWatchTimeForMedia({ MediaListCollection: { user: { id: 1 }, lists: [] } }, undefined, media)).toBeNull()
  })

  it('returns 0m for a loaded list without the title', () => {
    expect(estimateWatchTimeForMedia({
      MediaListCollection: {
        user: { id: 1 },
        lists: [{ entries: [{ mediaId: 7, progress: 10, repeat: 2 }] }]
      }
    }, 1, media)).toBe(0)
  })

  it('finds an entry across lists and does not double count duplicate custom-list entries', () => {
    const data = {
      MediaListCollection: {
        user: { id: 1 },
        lists: [
          { entries: [{ mediaId: 7, progress: 1, repeat: 0 }] },
          { entries: [{ mediaId: 42, progress: 3, repeat: 0 }, { mediaId: 42, progress: 3, repeat: 0 }] },
          { entries: [{ mediaId: 42, progress: 10, repeat: 6 }] }
        ]
      }
    }
    expect(estimateWatchTimeForMedia(data, 1, media)).toBe(72)
    expect(formatWatchTime(estimateWatchTimeForMedia(data, 1, media))).toBe('1h 12m')
  })
})
