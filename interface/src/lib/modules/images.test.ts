import { beforeEach, describe, expect, it, vi } from 'vitest'

import { clearImageCache, isAniListImage, resolveImage } from './images'

const nativeMock = vi.hoisted(() => ({ isApp: true }))
vi.mock('./native', () => ({ default: nativeMock }))

const ANILIST = 'https://s4.anilist.co/file/anilistcdn/media/anime/cover/large/bx1-abc.png'

function imageResponse (type = 'image/png') {
  return {
    ok: true,
    status: 200,
    blob: async () => new Blob(['image'], { type })
  } as unknown as Response
}

describe('isAniListImage', () => {
  it('accepts https AniList CDN hosts', () => {
    expect(isAniListImage(ANILIST)).toBe(true)
    expect(isAniListImage('https://s3.anilist.co/x.jpg')).toBe(true)
  })

  it('rejects other hosts, plain http, and invalid URLs', () => {
    expect(isAniListImage('https://example.com/x.png')).toBe(false)
    expect(isAniListImage('http://s4.anilist.co/x.png')).toBe(false)
    expect(isAniListImage('not a url')).toBe(false)
  })
})

describe('resolveImage', () => {
  let createObjectURL: ReturnType<typeof vi.fn>
  let revokeObjectURL: ReturnType<typeof vi.fn>
  let fetchMock: ReturnType<typeof vi.fn>

  beforeEach(() => {
    clearImageCache()
    nativeMock.isApp = true
    createObjectURL = vi.fn(() => `blob:${Math.random()}`)
    revokeObjectURL = vi.fn()
    Object.defineProperty(URL, 'createObjectURL', { configurable: true, value: createObjectURL })
    Object.defineProperty(URL, 'revokeObjectURL', { configurable: true, value: revokeObjectURL })
    fetchMock = vi.fn(async () => imageResponse())
    vi.stubGlobal('fetch', fetchMock)
  })

  it('returns empty for a missing source', async () => {
    expect(await resolveImage(null)).toBe('')
    expect(await resolveImage(undefined)).toBe('')
  })

  it('leaves non-AniList and browser sources untouched', async () => {
    expect(await resolveImage('https://example.com/x.png')).toBe('https://example.com/x.png')
    nativeMock.isApp = false
    expect(await resolveImage(ANILIST)).toBe(ANILIST)
    expect(fetchMock).not.toHaveBeenCalled()
  })

  it('fetches AniList images through the app and caches the blob URL', async () => {
    const first = await resolveImage(ANILIST)
    const second = await resolveImage(ANILIST)
    expect(first).toMatch(/^blob:/)
    expect(second).toBe(first)
    expect(fetchMock).toHaveBeenCalledTimes(1)
    expect(createObjectURL).toHaveBeenCalledTimes(1)
  })

  it('deduplicates concurrent requests', async () => {
    const [a, b] = await Promise.all([resolveImage(ANILIST), resolveImage(ANILIST)])
    expect(a).toBe(b)
    expect(fetchMock).toHaveBeenCalledTimes(1)
  })

  it('falls back to the original URL on failure', async () => {
    fetchMock.mockRejectedValueOnce(new Error('network'))
    expect(await resolveImage(ANILIST)).toBe(ANILIST)
  })

  it('rejects non-image responses', async () => {
    fetchMock.mockResolvedValueOnce(imageResponse('text/html'))
    expect(await resolveImage(ANILIST)).toBe(ANILIST)
    expect(createObjectURL).not.toHaveBeenCalled()
  })

  it('revokes cached blob URLs when cleared', async () => {
    const url = await resolveImage(ANILIST)
    clearImageCache()
    expect(revokeObjectURL).toHaveBeenCalledWith(url)
  })
})
