// Settings search. The index is read from the card markup itself, so a new card cannot be left out.
import { writable } from 'svelte/store'

export interface SettingEntry {
  id: string
  card: string
  route: string
  section: string
  title: string
  description: string
  options: string[]
  keys: string[]
  aliases: string[]
}

/** The card a selected result should scroll to. */
export const settingsTarget = writable('')
/** Cards of the open page which match the search, or null when everything is shown. */
export const settingsFilter = writable<Set<string> | null>(null)

// words people search for which the card itself does not use
const ALIASES: Record<string, string[]> = {
  'anime4k-upscaling': ['upscale', 'resolution', 'quality'],
  'auto-skip-intro-outro': ['opening', 'ending', 'op', 'ed'],
  'loading-spinner-position': ['loader', 'circle'],
  'preferred-audio-language': ['dub', 'sub'],
  notifications: ['alerts', 'bell'],
  history: ['recent', 'watched']
}

export function cardId (title: string) {
  return title.toLowerCase().replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '')
}

const TAG = /<(SettingCard|TabToggle)((?:\s+[\w:.-]+(?:=(?:'[^']*'|"[^"]*"|\{(?:[^{}]|\{[^{}]*\})*\}))?)*)\s*(\/?)>/g

function attribute (attributes: string, name: string) {
  const match = new RegExp(`(?:^|\\s)${name}=(?:'([^']*)'|"([^"]*)")`).exec(attributes)
  return match?.[1] ?? match?.[2] ?? ''
}

/** Labels of an option list such as `const items = { key: 'Label' }`. */
function optionLabels (name: string, sources: string[]) {
  for (const source of sources) {
    const body = new RegExp(`const ${name}\\b[^=]*=\\s*[{[]([\\s\\S]*?)\\n?\\s*[}\\]]`).exec(source)?.[1]
    if (body) return [...body.matchAll(/(?::|label:)\s*'([^']*)'/g)].map(m => m[1]!)
  }
  return []
}

export function parseCards (source: string, route: string, section: string, optionSources: string[] = []): SettingEntry[] {
  const entries: SettingEntry[] = []
  for (const match of source.matchAll(TAG)) {
    const [tag, name, attributes = '', selfClosing] = match
    const title = attribute(attributes, name === 'TabToggle' ? 'label' : 'title')
    if (!title) continue
    const card = cardId(title)
    const id = `${route}#${card}`
    if (entries.some(e => e.id === id)) continue
    const end = selfClosing ? -1 : source.indexOf(`</${name}>`, match.index)
    const block = tag + (end === -1 ? '' : source.slice(match.index + tag.length, end))
    entries.push({
      id,
      card,
      route,
      section,
      title,
      description: attribute(attributes, 'description'),
      options: [...block.matchAll(/items=\{(\w+)\}/g)].flatMap(m => optionLabels(m[1]!, [source, ...optionSources])),
      keys: [...new Set([...block.matchAll(/\$settings\.(\w+)/g)].map(m => m[1]!))],
      aliases: ALIASES[card] ?? []
    })
  }
  return entries
}

/** Every word has to appear somewhere. Matches in the title rank above aliases, options and descriptions. */
export function searchCards (entries: SettingEntry[], query: string) {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean)
  if (!words.length) return []
  return entries
    .map(entry => {
      const fields: Array<[string, number]> = [
        [entry.title, 10],
        [entry.aliases.join(' '), 6],
        [`${entry.options.join(' ')} ${entry.keys.join(' ')}`, 3],
        [`${entry.description} ${entry.section}`, 1]
      ]
      let score = entry.title.toLowerCase().startsWith(words.join(' ')) ? 10 : 0
      for (const word of words) {
        const best = fields.find(([text]) => text.toLowerCase().includes(word))
        if (!best) return { entry, score: -1 }
        score += best[1]
      }
      return { entry, score }
    })
    .filter(({ score }) => score >= 0)
    .sort((a, b) => b.score - a.score)
    .map(({ entry }) => entry)
}
