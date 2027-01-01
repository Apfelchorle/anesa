import { writable } from 'simple-store-svelte'

import type { Media } from './modules/anilist'

export const COMMITS_URL = 'https://api.github.com/repos/Apfelchorle/anesa/commits?path=interface'
export const WEB_URL = 'https://anesa.pages.dev'
export const SETUP_VERSION = 3

export const searchStore = writable<{episode: number, media: Media, download?: boolean} | undefined>(undefined)
