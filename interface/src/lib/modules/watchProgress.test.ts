import { get } from 'svelte/store'
import { beforeEach, describe, expect, it, vi } from 'vitest'

async function load () {
  vi.resetModules()
  return await import('./watchProgress')
}

describe('watchProgress', () => {
  beforeEach(() => {
    localStorage.clear()
    vi.resetModules()
  })

  it('stores and reads progress per media id', async () => {
    const { getAnimeProgress, setAnimeProgress } = await load()
    setAnimeProgress(1, { episode: 3, currentTime: 30, safeduration: 120 })
    expect(getAnimeProgress(1)).toEqual({ episode: 3, currentTime: 30, safeduration: 120 })
    expect(getAnimeProgress(2)).toBeUndefined()
  })

  it('persists progress to localStorage', async () => {
    const { setAnimeProgress } = await load()
    setAnimeProgress(1, { episode: 2, currentTime: 10, safeduration: 40 })
    expect(JSON.parse(localStorage.getItem('watchProgress') ?? '{}')).toEqual({
      1: { episode: 2, currentTime: 10, safeduration: 40 }
    })
  })

  it('derives a rounded percentage and episode', async () => {
    const { liveAnimeProgress, setAnimeProgress } = await load()
    setAnimeProgress(5, { episode: 4, currentTime: 50, safeduration: 200 })
    expect(get(liveAnimeProgress(5))).toEqual({ progress: 25, episode: 4 })
  })

  it('returns undefined for unknown media', async () => {
    const { liveAnimeProgress } = await load()
    expect(get(liveAnimeProgress(99))).toBeUndefined()
  })
})
