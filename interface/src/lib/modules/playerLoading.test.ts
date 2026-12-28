import { get } from 'svelte/store'
import { describe, expect, it } from 'vitest'

import {
  cancelPlayerLoading,
  hidePlayerLoading,
  isPlayerLoadingCurrent,
  playerLoading,
  resolvePlayerOrigin,
  showPlayerLoading
} from './playerLoading'

import type { Media } from './anilist'

const viewport = { width: 1000, height: 800 }

describe('resolvePlayerOrigin', () => {
  it('keeps valid pointer coordinates rounded', () => {
    expect(resolvePlayerOrigin({ clientX: 120.6, clientY: 340.2, detail: 1 }, viewport)).toEqual({ x: 121, y: 340 })
  })

  it('uses the exact center for keyboard activation', () => {
    expect(resolvePlayerOrigin({ clientX: 120, clientY: 340, detail: 0 }, viewport)).toEqual({ x: 500, y: 400 })
  })

  it('falls back to center for missing, NaN or off-screen coordinates', () => {
    expect(resolvePlayerOrigin(undefined, viewport)).toEqual({ x: 500, y: 400 })
    expect(resolvePlayerOrigin({ clientX: Number.NaN, clientY: 20 }, viewport)).toEqual({ x: 500, y: 400 })
    expect(resolvePlayerOrigin({ clientX: -10, clientY: 20 }, viewport)).toEqual({ x: 500, y: 400 })
    expect(resolvePlayerOrigin({ clientX: 1000, clientY: 20 }, viewport)).toEqual({ x: 500, y: 400 })
    expect(resolvePlayerOrigin({ clientX: 10, clientY: 900 }, viewport)).toEqual({ x: 500, y: 400 })
  })

  it('uses the center of the current target when pointer coordinates are unavailable', () => {
    const el = document.createElement('button')
    el.getBoundingClientRect = () => ({ left: 100, top: 50, width: 200, height: 100, right: 300, bottom: 150, x: 100, y: 50, toJSON: () => ({}) })
    expect(resolvePlayerOrigin({ detail: 1, currentTarget: el }, viewport)).toEqual({ x: 200, y: 100 })

    const fake = { getBoundingClientRect: () => ({ left: 100, top: 50, width: 200, height: 100 }) }
    expect(resolvePlayerOrigin({ detail: 1, currentTarget: fake as unknown as EventTarget }, viewport)).toEqual({ x: 500, y: 400 })
  })
})

describe('player loading tokens', () => {
  const media: Media = JSON.parse('{"id":1,"title":{"userPreferred":"Test Anime"}}')

  it('ignores stale hide callbacks after a newer load or cancellation', () => {
    const first = showPlayerLoading(media, { clientX: 10, clientY: 20, detail: 1 }, 'first')
    const second = showPlayerLoading(media, { clientX: 30, clientY: 40, detail: 1 }, 'second')
    expect(first).not.toBe(second)
    expect(isPlayerLoadingCurrent(first)).toBe(false)
    expect(isPlayerLoadingCurrent(second)).toBe(true)

    hidePlayerLoading(first)
    expect(get(playerLoading)?.hash).toBe('second')
    hidePlayerLoading(second)
    expect(get(playerLoading)).toBe(null)

    const third = showPlayerLoading(media, undefined, 'third')
    cancelPlayerLoading()
    expect(get(playerLoading)).toBe(null)
    expect(isPlayerLoadingCurrent(third)).toBe(false)
    hidePlayerLoading(third)
    expect(get(playerLoading)).toBe(null)
  })
})
