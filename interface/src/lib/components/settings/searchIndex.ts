import { parseCards } from '#lib/modules/settings/search'

const components = import.meta.glob<string>('/src/lib/components/settings/*Settings.svelte', { query: '?raw', import: 'default', eager: true })
const pages = import.meta.glob<string>('/src/routes/app/settings/*/+page.svelte', { query: '?raw', import: 'default', eager: true })
const optionSources = Object.values(import.meta.glob<string>('/src/lib/modules/settings/util.ts', { query: '?raw', import: 'default', eager: true }))

const SECTIONS: Record<string, string> = { storage: 'Torrents & Storage' }

export const sources = { ...components, ...pages }

export const searchIndex = Object.entries(sources).flatMap(([path, source]) => {
  // AppearanceSettings.svelte and settings/accounts/+page.svelte both name their route
  const name = (/(\w+)Settings\.svelte$/.exec(path)?.[1] ?? /settings\/(\w+)\/\+page/.exec(path)![1]!).toLowerCase()
  const section = SECTIONS[name] ?? name.charAt(0).toUpperCase() + name.slice(1)
  return parseCards(source, `/#/app/settings/${name}`, section, optionSources)
})
