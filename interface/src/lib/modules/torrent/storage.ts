import type { Media } from '../anilist'

const RESERVED_WINDOWS_NAMES = new Set([
  'CON', 'PRN', 'AUX', 'NUL',
  'COM1', 'COM2', 'COM3', 'COM4', 'COM5', 'COM6', 'COM7', 'COM8', 'COM9',
  'LPT1', 'LPT2', 'LPT3', 'LPT4', 'LPT5', 'LPT6', 'LPT7', 'LPT8', 'LPT9'
])

const MAX_FOLDER_CHARS = 80

const FORBIDDEN_CHARS = new Set('<>:"/\\|?*')

/** Mirrors the Rust `sanitize_folder_name` so both sides agree on the folder. */
export function sanitizeFolderName (input: string): string | null {
  const cleaned = [...input].map(char => {
    const code = char.charCodeAt(0)
    return code < 0x20 || code === 0x7f || FORBIDDEN_CHARS.has(char) ? ' ' : char
  }).join('')
  const collapsed = cleaned.replace(/\s+/g, ' ')
  const candidate = collapsed
    .trim()
    .replace(/^[. ]+/, '')
    .replace(/[. ]+$/, '')
    .trim()
  if (!candidate || candidate === '.' || candidate === '..') return null
  const stem = candidate.split('.')[0] ?? candidate
  if (RESERVED_WINDOWS_NAMES.has(stem.toUpperCase())) return null
  const limited = [...candidate].slice(0, MAX_FOLDER_CHARS).join('').trim().replace(/[. ]+$/, '')
  return limited || null
}

export function animeFolderName (media: Pick<Media, 'title'> & { id?: number }): string | null {
  const title = media.title?.userPreferred ?? media.title?.romaji ?? media.title?.english ?? media.title?.native
  const sanitized = title ? sanitizeFolderName(title) : null
  if (sanitized) return sanitized
  if (media.id != null && Number.isFinite(media.id)) return `media_${media.id}`
  return null
}
