import { describe, expect, it, vi } from 'vitest'

import { assColor, cacheKey, chunkLines, fromPlayhead, missingLanguages, normalizeLanguage, restoreTags, splitEvent, stripTags, translateLines } from './translate'

vi.mock('svelte-sonner', () => ({ toast: { error: vi.fn(), info: vi.fn(), warning: vi.fn() } }))
vi.mock('#lib/modules/native', () => ({ default: {} }))

describe('subtitle translation helpers', () => {
  it('normalizes language codes and names', () => {
    expect(['jpn', 'ja', 'jp'].map(l => normalizeLanguage(l))).toEqual(['jpn', 'jpn', 'jpn'])
    expect(['fre', 'fra', 'fr'].map(l => normalizeLanguage(l))).toEqual(['fre', 'fre', 'fre'])
    expect(normalizeLanguage('jpn', 'Romaji')).toBe('ja-ro')
    expect(normalizeLanguage(undefined)).toBe('eng')
  })

  it('only reports languages which no track has', () => {
    expect(missingLanguages(['eng', 'fre', 'ara'], [{ language: 'en' }, { language: 'ara' }])).toEqual(['fre'])
  })

  it('strips and restores override tags', () => {
    const { prefix, lines } = stripTags('{\\pos(1,2)}Hello {\\i1}there{\\i0}\\Nfriend')
    expect(lines).toEqual(['Hello there', 'friend'])
    expect(restoreTags(prefix, ['Salut', 'ami'])).toBe('{\\pos(1,2)}Salut\\Nami')
  })

  it('converts colors, splits events, chunks and builds keys', () => {
    expect(assColor('#112233')).toBe('&H332211&')
    expect(splitEvent('0,0,Default,,0,0,0,,a, b', 8)).toEqual(['0,0,Default,,0,0,0,,', 'a, b'])
    expect(chunkLines(['aaaa', 'bbbb', 'cc'], 10)).toEqual([['aaaa', 'bbbb'], ['cc']])
    expect(cacheKey('h', 1, 2, 'fre')).toBe('anesa:translation:h:1:2:fre')
  })

  it('translates from the playhead first', () => {
    const cues = [0, 50_000, 95_000, 120_000].map(time => ({ time }))
    expect(fromPlayhead(cues, 100_000).map(c => c.time)).toEqual([95_000, 120_000, 0, 50_000])
  })

  it('splits a chunk when lines get merged', async () => {
    const request = vi.fn(async (text: string) => text.includes('\n') ? 'merged' : text.toUpperCase())
    await expect(translateLines(['a', 'b'], 'en', 'fr', 'translate', request)).resolves.toEqual(['A', 'B'])
  })
})
