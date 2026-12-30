// Helpers for auto-translated subtitle tracks. Cue text only leaves the machine through `translate`.
import { toast } from 'svelte-sonner'

import { createQueue, parseRetryAfter, TranslateError } from './translateQueue'

import native from '#lib/modules/native'

export const EXTRA_LANGUAGES = {
  'ja-ro': 'Japanese (Romanized)',
  ara: 'Arabic',
  fre: 'French',
  eng: 'English'
} as const

export type ExtraLanguage = keyof typeof EXTRA_LANGUAGES
export type TranslateMode = 'translate' | 'romanize'

const ALIASES: Record<string, string> = {
  jpn: 'jpn',
  ja: 'jpn',
  jp: 'jpn',
  japanese: 'jpn',
  ara: 'ara',
  ar: 'ara',
  arabic: 'ara',
  fre: 'fre',
  fra: 'fre',
  fr: 'fre',
  french: 'fre',
  eng: 'eng',
  en: 'eng',
  english: 'eng',
  'ja-ro': 'ja-ro',
  'ja-latn': 'ja-ro',
  romaji: 'ja-ro',
  romanji: 'ja-ro'
}

const GOOGLE_CODES: Record<string, string> = { jpn: 'ja', 'ja-ro': 'ja', ara: 'ar', fre: 'fr', eng: 'en' }

export function normalizeLanguage (language?: string, name?: string): string {
  if (/\broma[n]?ji\b|romanized/i.test(`${language ?? ''} ${name ?? ''}`)) return 'ja-ro'
  const value = (language ?? '').trim().toLowerCase()
  if (!value) return 'eng'
  return ALIASES[value] ?? ALIASES[value.split(/[\s_(-]/)[0]!] ?? value
}

export function googleCode (language: string) {
  return GOOGLE_CODES[language] ?? 'auto'
}

export function missingLanguages (wanted: readonly string[], tracks: ReadonlyArray<{ language?: string, name?: string }>): ExtraLanguage[] {
  const present = new Set(tracks.map(t => normalizeLanguage(t.language, t.name)))
  return wanted.filter((l): l is ExtraLanguage => l in EXTRA_LANGUAGES && !present.has(l))
}

// keeps the leading override block (position, alignment, ...), drops inline ones which can't be placed in a translation
export function stripTags (text: string) {
  const prefix = /^(?:\{[^}]*\})+/.exec(text)?.[0] ?? ''
  const drawing = /\{[^}]*\\p[1-9]/.test(text)
  const lines = text.slice(prefix.length).replace(/\{[^}]*\}/g, '').replace(/\\h/g, ' ').split(/\\[Nn]/).map(l => l.trim())
  return { prefix, lines, drawing }
}

export function restoreTags (prefix: string, lines: string[]) {
  // braces would be read as override tags
  return prefix + lines.map(l => l.replace(/[{}]/g, '')).join('\\N')
}

// '#rrggbb' to ASS &HBBGGRR&
export function assColor (hex: string) {
  const match = /^#?([\da-f]{2})([\da-f]{2})([\da-f]{2})$/i.exec(hex)
  if (!match) return '&HFFFFFF&'
  const [, r, g, b] = match
  return `&H${b}${g}${r}&`.toUpperCase()
}

export function colorTags (start: string, end: string, duration: number) {
  return `{\\1c${assColor(start)}\\t(0,${Math.max(1, Math.round(duration))},\\1c${assColor(end)})}`
}

// event lines have `commas` fields before the text, which may itself contain commas
export function splitEvent (line: string, commas: number): [string, string] {
  let index = -1
  for (let i = 0; i < commas; i++) {
    index = line.indexOf(',', index + 1)
    if (index === -1) return [line, '']
  }
  return [line.slice(0, index + 1), line.slice(index + 1)]
}

// big chunks mean few requests, which is what keeps the service from refusing. the native side takes 8000
export function chunkLines (lines: string[], max = 4500) {
  const chunks: string[][] = []
  let size = 0
  for (const line of lines) {
    if (!chunks.length || size + line.length + 1 > max) {
      chunks.push([])
      size = 0
    }
    chunks[chunks.length - 1]!.push(line)
    size += line.length + 1
  }
  return chunks
}

export function cacheKey (hash: string, file: number | string, track: number | string, language: string) {
  return `anesa:translation:${hash}:${file}:${track}:${language}`
}

const CACHE_INDEX = 'anesa:translation-index'
const CACHE_LIMIT = 12

export function readCache (key: string): Map<string, string> {
  try {
    return new Map(JSON.parse(localStorage.getItem(key) ?? '[]') as Array<[string, string]>)
  } catch {
    return new Map()
  }
}

export function writeCache (key: string, cache: Map<string, string>) {
  try {
    const index = (JSON.parse(localStorage.getItem(CACHE_INDEX) ?? '[]') as string[]).filter(k => k !== key)
    index.push(key)
    while (index.length > CACHE_LIMIT) localStorage.removeItem(index.shift()!)
    localStorage.setItem(CACHE_INDEX, JSON.stringify(index))
    localStorage.setItem(key, JSON.stringify([...cache]))
  } catch {}
}

export function parseResponse (data: unknown, mode: TranslateMode): string {
  const segments = (Array.isArray(data) && Array.isArray(data[0]) ? data[0] : []) as Array<Array<string | null>>
  const result = segments.map(s => (mode === 'romanize' ? s[3] : s[0]) ?? '').join('')
  if (!result) throw new Error('Empty translation response')
  return result
}

// shared by every track, language and player, so the service sees one slow client
const enqueue = createQueue({
  onCooldown: ms => {
    toast.warning('Subtitle translation paused', {
      id: 'translation-cooldown',
      description: `The translation service is refusing requests. Retrying in about ${Math.ceil(ms / 60_000)} min.`,
      duration: 15_000
    })
  }
})

export function translate (text: string, source: string, target: string, mode: TranslateMode = 'translate'): Promise<string> {
  return enqueue(JSON.stringify([source, target, mode, text]), () => request(text, source, target, mode))
}

async function request (text: string, source: string, target: string, mode: TranslateMode): Promise<string> {
  if (native.translateText) return await native.translateText(text, source, target, mode)

  const params = new URLSearchParams({ client: 'gtx', sl: source, tl: target, dt: mode === 'romanize' ? 'rm' : 't' })
  const res = await fetch(`https://translate.googleapis.com/translate_a/single?${params}`, {
    method: 'POST',
    body: new URLSearchParams({ q: text }),
    signal: AbortSignal.timeout(10_000)
  })
  if (!res.ok) throw new TranslateError(res.status, parseRetryAfter(res.headers.get('retry-after')))
  return parseResponse(await res.json(), mode)
}

// translates line by line in as few requests as possible, splitting when the service merges lines
export async function translateLines (lines: string[], source: string, target: string, mode: TranslateMode, request = translate): Promise<string[]> {
  if (!lines.length) return []
  const result = (await request(lines.join('\n'), source, target, mode)).split('\n')
  if (result.length === lines.length) return result.map(l => l.trim())
  if (lines.length === 1) return [result.join(' ').trim()]
  const half = Math.ceil(lines.length / 2)
  return [
    ...await translateLines(lines.slice(0, half), source, target, mode, request),
    ...await translateLines(lines.slice(half), source, target, mode, request)
  ]
}

/** Cues from just before `now` first, in order, then the ones already watched. */
export function fromPlayhead<T extends { time: number }> (cues: T[], now: number, lead = 10_000) {
  const order = (cue: T) => cue.time >= now - lead ? 0 : 1
  return [...cues].sort((a, b) => order(a) - order(b) || a.time - b.time)
}

// fills `cache` for every line which isn't in it yet
export async function fillCache (cache: Map<string, string>, lines: string[], source: string, language: ExtraLanguage, { onChunk = () => {}, stopped = () => false }: { onChunk?: () => void, stopped?: () => boolean } = {}) {
  const missing = [...new Set(lines)].filter(l => l && !cache.has(l))
  for (const chunk of chunkLines(missing)) {
    if (stopped()) return
    let result: string[]
    if (language === 'ja-ro') {
      const japanese = source === 'jpn' ? chunk : await translateLines(chunk, googleCode(source), 'ja', 'translate')
      result = await translateLines(japanese, 'ja', 'en', 'romanize')
    } else {
      result = await translateLines(chunk, googleCode(source), googleCode(language), 'translate')
    }
    chunk.forEach((line, i) => cache.set(line, result[i]!))
    onChunk()
  }
}
