import { writable } from 'simple-store-svelte'

import type { Media } from './anilist'

export interface PlayerLoadingData {
  media: Media
  x: number
  y: number
  startedAt: number
  hash?: string
}

export interface LoadingOriginEvent {
  clientX?: number
  clientY?: number
  detail?: number
  currentTarget?: EventTarget | null
}

export interface PlayerOrigin {
  x: number
  y: number
}

export const playerLoading = writable<PlayerLoadingData | null>(null)
export const playerOrigin = writable<PlayerOrigin | null>(null)

/** Last click origin, used to grow the real player out of the same point. */
export let lastPlayerOrigin: PlayerOrigin | null = null

let loadingToken = 0

function viewportSize () {
  if (typeof window === 'undefined') return { width: 0, height: 0 }
  return { width: window.innerWidth, height: window.innerHeight }
}

/**
 * Resolve a click/keyboard origin into viewport coordinates. Keyboard
 * activation (detail === 0) and invalid or off-screen coordinates fall back to
 * the exact center of the viewport.
 */
export function resolvePlayerOrigin (
  event?: LoadingOriginEvent | null,
  viewport: { width: number, height: number } = viewportSize()
): PlayerOrigin {
  const width = Number.isFinite(viewport.width) && viewport.width > 0 ? viewport.width : 0
  const height = Number.isFinite(viewport.height) && viewport.height > 0 ? viewport.height : 0
  const center = { x: Math.round(width / 2), y: Math.round(height / 2) }
  if (!event || event.detail === 0) return center

  let x = event.clientX
  let y = event.clientY

  if (
    (!Number.isFinite(x) || !Number.isFinite(y)) &&
    typeof Element !== 'undefined' &&
    event.currentTarget instanceof Element &&
    typeof event.currentTarget.getBoundingClientRect === 'function'
  ) {
    const rect = event.currentTarget.getBoundingClientRect()
    x = rect.left + rect.width / 2
    y = rect.top + rect.height / 2
  }

  if (typeof x !== 'number' || typeof y !== 'number') return center
  const validX = Number.isFinite(x) && x >= 0 && x < width
  const validY = Number.isFinite(y) && y >= 0 && y < height
  if (!validX || !validY) return center

  return { x: Math.round(x), y: Math.round(y) }
}

export function rememberPlayerOrigin (event?: LoadingOriginEvent | null) {
  lastPlayerOrigin = resolvePlayerOrigin(event)
  playerOrigin.set(lastPlayerOrigin)
}

export function showPlayerLoading (media: Media, event?: LoadingOriginEvent | null, hash?: string) {
  const origin = resolvePlayerOrigin(event)
  const token = ++loadingToken
  lastPlayerOrigin = origin
  playerOrigin.set(origin)
  playerLoading.set({ media, x: origin.x, y: origin.y, startedAt: Date.now(), hash })
  return token
}

/** Hide the overlay for a specific load, ignoring stale callbacks. */
export function hidePlayerLoading (token?: number) {
  if (token !== undefined && token !== loadingToken) return
  playerLoading.set(null)
}

/** Cancel the current load and invalidate its navigation/callback token. */
export function cancelPlayerLoading () {
  loadingToken += 1
  playerLoading.set(null)
}

export function isPlayerLoadingCurrent (token: number) {
  return token === loadingToken
}
