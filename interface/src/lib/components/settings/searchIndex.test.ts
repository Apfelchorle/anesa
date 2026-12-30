import { describe, expect, it } from 'vitest'

import { searchIndex, sources } from './searchIndex'

import { cardId, searchCards } from '#lib/modules/settings/search'

describe('settings search', () => {
  it('indexes every setting card', () => {
    for (const [path, source] of Object.entries(sources)) {
      for (const [, name, title] of source.matchAll(/<(SettingCard|TabToggle)\b[\s\S]*?\s(?:title|label)=['"]([^'"]*)['"]/g)) {
        expect(searchIndex.some(e => e.card === cardId(title!)), `${name} "${title}" in ${path}`).toBe(true)
      }
      // a card without a literal title could not be found
      const cards = source.match(/<(SettingCard|TabToggle)\b/g)?.length ?? 0
      const titled = source.match(/<(SettingCard|TabToggle)\b[^\n]*?\s(title|label)=['"]/g)?.length ?? 0
      expect(titled, path).toBe(cards)
    }
  })

  it('finds cards by title, option and alias', () => {
    const titles = (query: string) => searchCards(searchIndex, query).map(e => e.title)
    expect(titles('spinner')[0]).toBe('Loading Spinner Position')
    expect(titles('japanese')).toContain('Preferred Audio Language')
    expect(titles('upscale')).toContain('Anime4K Upscaling')
    expect(titles('zzzz')).toEqual([])
  })
})
