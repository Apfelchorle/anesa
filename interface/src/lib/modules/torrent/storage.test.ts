import { describe, expect, it } from 'vitest'

import { animeFolderName, sanitizeFolderName } from './storage'

describe('sanitizeFolderName', () => {
  it('removes forbidden characters and collapses whitespace', () => {
    expect(sanitizeFolderName('  One   Piece: Wano/Arc?  ')).toBe('One Piece Wano Arc')
    expect(sanitizeFolderName('Made in Abyss')).toBe('Made in Abyss')
  })

  it('strips path traversal and control characters', () => {
    expect(sanitizeFolderName('../escape')).toBe('escape')
    expect(sanitizeFolderName('..\\..\\escape')).toBe('escape')
    expect(sanitizeFolderName('/etc/passwd')).toBe('etc passwd')
    expect(sanitizeFolderName('a\u0000b')).toBe('a b')
    expect(sanitizeFolderName('a/b\\c')).toBe('a b c')
  })

  it('rejects empty and reserved windows names', () => {
    expect(sanitizeFolderName('')).toBeNull()
    expect(sanitizeFolderName('...')).toBeNull()
    expect(sanitizeFolderName('CON')).toBeNull()
    expect(sanitizeFolderName('nul.txt')).toBeNull()
  })

  it('limits folder length', () => {
    expect(sanitizeFolderName('a'.repeat(200))).toHaveLength(80)
  })
})

describe('animeFolderName', () => {
  it('uses the preferred title when available', () => {
    expect(animeFolderName({ title: { userPreferred: 'One Piece', romaji: 'One Piece', english: 'One Piece', native: null } })).toBe('One Piece')
    expect(animeFolderName({ title: { userPreferred: null, romaji: 'Frieren', english: 'Frieren: Beyond Journey\'s End', native: null } })).toBe('Frieren')
  })

  it('falls back to the media id when no usable title exists', () => {
    expect(animeFolderName({ id: 42, title: { userPreferred: '...', romaji: '...', english: null, native: null } })).toBe('media_42')
    expect(animeFolderName({ title: { userPreferred: ':', romaji: null, english: null, native: null } })).toBeNull()
  })
})
