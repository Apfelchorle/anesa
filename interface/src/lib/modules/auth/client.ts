import { readable } from 'simple-store-svelte'
import { tick } from 'svelte'
import { derived, get, writable, type Readable, type Writable } from 'svelte/store'
import { persisted } from 'svelte-persisted-store'

import { client, episodes, type Media } from '../anilist'

import kitsu from './kitsu'
import local from './local'
import mal from './mal'
import simkl from './simkl'

import type { Entry, FullMediaList, UserFrag } from '../anilist/queries'
import type { ResultOf, VariablesOf } from 'gql.tada'

import { derivedArray, derivedTeardown } from '#lib/utils'

export default new class AuthAggregator {
  hasAuth = readable(this.checkAuth(), set => {
    const unsub = [
      client.client.viewer.subscribe(() => set(this.checkAuth())),
      kitsu.viewer.subscribe(() => set(this.checkAuth())),
      mal.viewer.subscribe(() => set(this.checkAuth())),
      simkl.viewer.subscribe(() => set(this.checkAuth()))
    ]

    return () => unsub.forEach(fn => fn())
  })

  viewer = derived([client.client.viewer, kitsu.viewer, mal.viewer, simkl.viewer], ([$anilistViewer, $kitsuViewer, $malViewer, $simklViewer]) => {
    if ($anilistViewer?.viewer?.id) return $anilistViewer.viewer
    if ($kitsuViewer?.id) return $kitsuViewer
    if ($malViewer?.id) return $malViewer
    if ($simklViewer?.id) return $simklViewer
    return null
  })

  syncSettings = persisted('syncSettings', { al: true, local: true, kitsu: true, mal: true, simkl: true })
  // AUTH

  anilist () {
    return !!client.client.viewer.value?.viewer?.id
  }

  kitsu () {
    return !!kitsu.id()
  }

  mal () {
    return !!mal.id()
  }

  simkl () {
    return !!simkl.id()
  }

  checkAuth () {
    return this.anilist() || this.kitsu() || this.mal() || this.simkl()
  }

  id () {
    if (this.anilist()) return client.client.viewer.value!.viewer?.id
    if (this.kitsu()) return kitsu.id()
    if (this.simkl()) return simkl.id()

    return -1
  }

  profile (): ResultOf<typeof UserFrag> | undefined {
    if (this.anilist()) return client.client.viewer.value?.viewer ?? undefined
    if (this.kitsu()) return kitsu.profile()
    if (this.mal()) return mal.profile()
    if (this.simkl()) return simkl.profile()
  }

  medialists = derived(
    [client.medialists, kitsu.userlist, mal.userlist, simkl.userlist, local.userlist],
    ([$client, $kitsu, $mal, $simkl, $local]) => {
      if (this.anilist()) return $client
      if (this.kitsu()) return $kitsu
      if (this.mal()) return $mal
      if (this.simkl()) return $simkl
      return $local
    }
  )

  _entryCache = new Map<number, Readable<ResultOf<typeof FullMediaList> | null>>()
  _entryOverrides = writable(new Map<number, ResultOf<typeof FullMediaList> | null>())
  _favOverrides = writable(new Map<number, boolean>())
  _entryTokens = new Map<number, number>()
  _favTokens = new Map<number, number>()

  mediaListEntry (mediaId: number) {
    const cached = this._entryCache.get(mediaId)
    if (cached) return cached

    const base = derivedTeardown(
      [this.medialists, this._entryOverrides],
      ([$medialists, $overrides], set: (v: ResultOf<typeof FullMediaList> | null) => void) => {
        if ($overrides.has(mediaId)) {
          set($overrides.get(mediaId) ?? null)
        } else {
          set($medialists.get(mediaId) ?? null)
        }

        return (teardown) => {
          if (teardown) this._entryCache.delete(mediaId)
        }
      }
    )

    this._entryCache.set(mediaId, base)
    return base
  }

  isFavourite (media: Pick<Media, 'isFavourite' | 'id'>) {
    if (this.anilist()) return !!media.isFavourite
    if (this.kitsu()) return kitsu.isFav(media.id)

    return !!local.get(media.id)?.isFavourite
  }

  favourite (media: Pick<Media, 'isFavourite' | 'id'>) {
    return derived(
      [this._favOverrides, kitsu.favorites, local.entries],
      ([$overrides]) => {
        if ($overrides.has(media.id)) return $overrides.get(media.id)!
        return this.isFavourite(media)
      }
    )
  }

  _clearOverride<T> (store: Writable<Map<number, T>>, tokens: Map<number, number>, id: number, token: number) {
    if (tokens.get(id) !== token) return
    tokens.delete(id)
    store.update(map => {
      if (!map.has(id)) return map
      const next = new Map(map)
      next.delete(id)
      return next
    })
  }

  // Drop the clicked state if the change failed, or once the list data shows it. Otherwise keep it,
  // as a list cache that did not update would make the button jump back.
  _settleEntry (id: number, token: number, results: Array<PromiseSettledResult<boolean>>) {
    const [primary] = results
    const saved = primary?.status === 'fulfilled' && primary.value
    const wanted = get(this._entryOverrides).get(id)
    if (saved && get(this.medialists).get(id)?.status !== wanted?.status) return
    this._clearOverride(this._entryOverrides, this._entryTokens, id, token)
  }

  // QUERIES/MUTATIONS

  schedule (onList: boolean | null = true, date: Date) {
    if (this.anilist()) return client.schedule(undefined, onList, date)
    if (this.kitsu()) return kitsu.schedule(onList, date)
    if (this.mal()) return mal.schedule(onList, date)
    if (this.simkl()) return simkl.schedule(onList, date)

    return local.schedule(onList, date)
  }

  async toggleFav (media: Pick<Media, 'isFavourite' | 'id'> & { type?: Media['type'] }) {
    const id = media.id
    // manga only syncs to AniList and the local list
    const manga = media.type === 'MANGA'
    const previous = get(this.favourite(media))
    const token = (this._favTokens.get(id) ?? 0) + 1
    this._favTokens.set(id, token)
    this._favOverrides.update(map => new Map(map).set(id, !previous))

    const tasks: Array<Promise<boolean>> = []
    if (this.anilist()) tasks.push(client.toggleFav(id, manga ? 'MANGA' : 'ANIME').catch(() => false))
    if (!manga && this.kitsu()) tasks.push(kitsu.toggleFav(id).catch(() => false))
    tasks.push(local.toggleFav(id).catch(() => false))

    const results = await Promise.allSettled(tasks)
    await tick()
    // the first task is the signed in provider. only undo the click if it failed
    const [primary] = results
    if (!(primary?.status === 'fulfilled' && primary.value)) this._clearOverride(this._favOverrides, this._favTokens, id, token)
    return results.some(result => result.status === 'fulfilled' && result.value)
  }

  planningIDs = derivedArray([client.planningIDs, kitsu.planningIDs, local.planningIDs, mal.planningIDs, simkl.planningIDs], ([$client, $kitsu, $local, $mal, $simkl]) => {
    if (this.anilist()) return $client
    if (this.kitsu()) return $kitsu
    if (this.mal()) return $mal
    if (this.simkl()) return $simkl
    if ($local.length) return $local
    return null
  })

  continueIDs = derivedArray([client.continueIDs, kitsu.continueIDs, local.continueIDs, mal.continueIDs, simkl.continueIDs], ([$client, $kitsu, $local, $mal, $simkl]) => {
    if (this.anilist()) return $client
    if (this.kitsu()) return $kitsu
    if (this.mal()) return $mal
    if (this.simkl()) return $simkl
    if ($local.length) return $local
    return null
  })

  sequelIDs = derivedArray([client.sequelIDs], ([$client]) => {
    if (this.anilist()) return $client
    return null
  })

  async watch (outdated: Media, progress: number) {
    if (!isFinite(progress) || progress < 0) return
    const media = (await client.single(outdated.id, navigator.onLine ? 'network-only' : 'cache-first')).data?.Media ?? outdated
    const totalEps = episodes(media) || 1 // episodes or movie which is single episode
    if (totalEps < progress) return // woah, bad data from resolver?!

    const mediaList = get(this.mediaListEntry(media.id))

    const currentProgress = mediaList?.progress ?? 0
    if (currentProgress >= progress) return

    // there's an edge case here that episodes returns 1, because anilist doesn't have episode count for an airing show without an expected end date
    // this can set a media to completed when it shouldn't be, so we check if the media is finished or has episodes
    const canBeCompleted = media.status === 'FINISHED' || media.episodes != null

    const status =
      totalEps === progress && canBeCompleted
        ? 'COMPLETED'
        : mediaList?.status === 'REPEATING' ? 'REPEATING' : 'CURRENT'

    const lists = (mediaList?.customLists as Array<{enabled: boolean, name: string}> | undefined)?.filter(({ enabled }) => enabled).map(({ name }) => name) ?? []

    return await this.entry({ id: media.id, progress, status, lists })
  }

  async delete (media: Media) {
    const sync = get(this.syncSettings)
    const manga = media.type === 'MANGA'
    const id = media.id
    const previous = get(this.mediaListEntry(id))
    const token = (this._entryTokens.get(id) ?? 0) + 1
    this._entryTokens.set(id, token)
    this._entryOverrides.update(map => new Map(map).set(id, null))

    const tasks: Array<Promise<boolean>> = []
    if (sync.al && this.anilist()) tasks.push(client.deleteEntry(previous?.id).catch(() => false))
    if (!manga && sync.kitsu && this.kitsu()) tasks.push(kitsu.deleteEntry(media).catch(() => false))
    if (!manga && sync.mal && this.mal()) tasks.push(mal.deleteEntry(media).catch(() => false))
    if (!manga && sync.simkl && this.simkl()) tasks.push(simkl.deleteEntry(media).catch(() => false))
    if (sync.local) tasks.push(local.deleteEntry(media).catch(() => false))

    const results = await Promise.allSettled(tasks)
    await tick()
    this._settleEntry(id, token, results)
    return results.some(result => result.status === 'fulfilled' && result.value)
  }

  async entry (variables: VariablesOf<typeof Entry>, type: 'ANIME' | 'MANGA' = 'ANIME') {
    const sync = get(this.syncSettings)
    const manga = type === 'MANGA'
    variables.lists ??= []
    // Keep the legacy list name: existing AniList entries use it, and renaming it
    // would create a duplicate custom list. See documentation/REBRAND_PLAN.md.
    if (!variables.lists.includes('Watched using Hayase')) {
      variables.lists.push('Watched using Hayase')
    }

    const id = variables.id
    const previous = get(this.mediaListEntry(id))
    const optimistic: ResultOf<typeof FullMediaList> = {
      id: previous?.id ?? -1,
      mediaId: id,
      status: variables.status ?? previous?.status ?? null,
      progress: variables.progress ?? previous?.progress ?? null,
      progressVolumes: variables.progressVolumes ?? previous?.progressVolumes ?? null,
      repeat: variables.repeat ?? previous?.repeat ?? null,
      score: variables.score ?? previous?.score ?? null,
      customLists: variables.lists.map(name => ({ enabled: true, name: name ?? '' }))
    }

    const token = (this._entryTokens.get(id) ?? 0) + 1
    this._entryTokens.set(id, token)
    this._entryOverrides.update(map => new Map(map).set(id, optimistic))

    const tasks: Array<Promise<boolean>> = []
    if (sync.al && this.anilist()) tasks.push(client.entry(variables).catch(() => false))
    if (!manga && sync.kitsu && this.kitsu()) tasks.push(kitsu.entry(variables).catch(() => false))
    if (!manga && sync.mal && this.mal()) tasks.push(mal.entry(variables).catch(() => false))
    if (!manga && sync.simkl && this.simkl()) tasks.push(simkl.entry(variables).catch(() => false))
    if (sync.local) tasks.push(local.entry(variables).catch(() => false))

    const results = await Promise.allSettled(tasks)
    await tick()
    this._settleEntry(id, token, results)
    return results.some(result => result.status === 'fulfilled' && result.value)
  }

  async setInitialState (media: Media, episode: number) {
    if (episode !== 1) return
    // media is sourced from last torrent cache from local storage, which LIKELY is outdated as it doesn't use urql cache
    // so we fetch the media again to get the latest mediaListEntry
    const updatedMedia = (await client.single(media.id, 'cache-first')).data?.Media ?? media
    const mediaList = get(this.mediaListEntry(updatedMedia.id))

    if (!mediaList) return await this.entry({ id: media.id, progress: 0, status: 'CURRENT' })

    // for single episode media don't set to REPEATING, as restarting the app over and over again will keep setting it to REPEATING, then COMPLETED
    // which means movies won't auto mark as REPEATING, sucks, but necessary
    if (episodes(updatedMedia) === 1 && mediaList.status === 'COMPLETED') return

    if (['COMPLETED', 'PLANNING', 'PAUSED'].includes(mediaList.status ?? '')) {
      const status = mediaList.status === 'COMPLETED' ? 'REPEATING' : 'CURRENT'
      const lists = (mediaList.customLists as Array<{enabled: boolean, name: string}> | undefined)?.filter(({ enabled }) => enabled).map(({ name }) => name) ?? []

      return await this.entry({ id: media.id, progress: 0, status, lists })
    }
  }
}()
