import { get, writable } from 'svelte/store'
import { beforeEach, describe, expect, it, vi } from 'vitest'

vi.mock('./anilist', () => ({
  client: {
    userlists: { subscribe: vi.fn(() => () => {}) },
    client: {
      viewer: { value: undefined },
      query: vi.fn(async () => ({}))
    }
  }
}))

vi.mock('./settings', () => ({
  settings: writable({ releaseNotifications: true })
}))

const now = Date.UTC(2026, 11, 6, 12, 0, 0)

async function load () {
  vi.resetModules()
  return await import('./notifications')
}

function entry ({ media = {}, ...overrides }: { media?: Record<string, unknown> } & Record<string, unknown> = {}) {
  return {
    progress: 1,
    ...overrides,
    media: {
      id: 1,
      status: 'RELEASING',
      title: { userPreferred: 'Test Anime' },
      coverImage: { extraLarge: 'https://example.com/cover.jpg' },
      nextAiringEpisode: { episode: 2, airingAt: now / 1000 - 60 },
      ...media
    }
  }
}

describe('release notifications', () => {
  beforeEach(() => {
    localStorage.clear()
    vi.resetModules()
  })

  it('creates a notification for an aired, unwatched episode', async () => {
    const { buildReleaseNotifications } = await load()
    const [notification] = buildReleaseNotifications([entry()], now)

    expect(notification).toMatchObject({
      id: '1:2:sub',
      mediaId: 1,
      episode: 2,
      title: 'Test Anime',
      image: 'https://example.com/cover.jpg'
    })
  })

  it('skips upcoming and already watched episodes', async () => {
    const { buildReleaseNotifications } = await load()
    const firstEpisodeUpcoming = entry({ media: { nextAiringEpisode: { episode: 1, airingAt: now / 1000 + 60 } } })
    const watched = entry({ progress: 2 })

    expect(buildReleaseNotifications([firstEpisodeUpcoming, watched], now)).toEqual([])
  })

  it('derives the previous weekly episode while the next one is upcoming', async () => {
    const { buildReleaseNotifications } = await load()
    const upcoming = entry({ progress: 1, media: { nextAiringEpisode: { episode: 3, airingAt: now / 1000 + 3 * 24 * 60 * 60 } } })

    const [notification] = buildReleaseNotifications([upcoming], now)

    expect(notification).toMatchObject({ id: '1:2:sub', episode: 2 })
    expect(notification?.airedAt).toBeLessThan(now)
  })

  it('deduplicates while preserving read state and original creation time', async () => {
    const { mergeNotifications } = await load()
    const first = { id: '1:2:sub', mediaId: 1, episode: 2, title: 'Old', airedAt: now - 1000, createdAt: now - 500, readAt: now - 100 }
    const next = { id: '1:2:sub', mediaId: 1, episode: 2, title: 'New', airedAt: now - 1000, createdAt: now }
    const other = { id: '2:1:sub', mediaId: 2, episode: 1, title: 'Other', airedAt: now + 1, createdAt: now }

    const merged = mergeNotifications([first], [next, other], 10)

    expect(merged).toHaveLength(2)
    expect(merged[0]?.id).toBe('2:1:sub')
    expect(merged[1]).toMatchObject({ title: 'New', createdAt: first.createdAt, readAt: first.readAt })
  })

  it('marks one or all notifications as read and clears them', async () => {
    const { notifications, markNotificationRead, markAllNotificationsRead, clearNotifications } = await load()
    notifications.set([
      { id: '1:2:sub', mediaId: 1, episode: 2, title: 'One', airedAt: now, createdAt: now },
      { id: '2:3:sub', mediaId: 2, episode: 3, title: 'Two', airedAt: now, createdAt: now }
    ])

    markNotificationRead('1:2:sub', now)
    expect(get(notifications)[0]?.readAt).toBe(now)
    expect(get(notifications)[1]?.readAt).toBeUndefined()

    markAllNotificationsRead(now + 1)
    expect(get(notifications)[0]?.readAt).toBe(now)
    expect(get(notifications)[1]?.readAt).toBe(now + 1)

    clearNotifications()
    expect(get(notifications)).toEqual([])
  })
})
