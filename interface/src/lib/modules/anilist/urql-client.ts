import { authExchange } from '@urql/exchange-auth'
import { Client, fetchExchange, mapExchange } from '@urql/svelte'
// import Bottleneck from 'bottleneck'
import Debug from 'debug'
import { writable } from 'simple-store-svelte'
import { get } from 'svelte/store'
import { pipe, tap } from 'wonka'

import { anilistClientID, anilistClientSecret } from '../settings'

import { makeDefaultStorage } from './exchanges/defaultstorage.ts'
import { cacheOnErrorExchange } from './exchanges/error.ts'
import { offlineExchange } from './exchanges/offline.ts'
import { refocusExchange } from './exchanges/refocus.ts'
import { retryExchange } from './exchanges/retry.ts'
import gql from './gql'
import { CommentFrag, type DeleteEntry, UpdateUser, type Entry, FullMedia, ThreadFrag, type ToggleFavourite, UserLists, Viewer } from './queries'
import schema from './schema.json' with { type: 'json' }

import type { CombinedError, Operation } from '@urql/core'
import type { ResultOf } from 'gql.tada'

import native from '#lib/modules/native'
import { safeLocalStorage } from '#lib/utils'

const debug = Debug('ui:urql')

// gql.tada uses `@_unmask` for fragment-masking types. It is not part of the
// AniList schema and must never be sent over the wire. The typed operations in
// queries.ts keep the directive for the type system; this strips it at runtime.
type AstNode = Record<string, unknown>

function isDirective (node: unknown): node is { kind: string, name?: { value?: string } } {
  return !!node && typeof node === 'object' && (node as { kind?: unknown }).kind === 'Directive'
}

const stripDirectives = (node: unknown, names: Set<string>): unknown => {
  if (!node || typeof node !== 'object') return node
  if (Array.isArray(node)) {
    const out: unknown[] = []
    for (const item of node) {
      if (isDirective(item) && names.has(item.name?.value ?? '')) continue
      out.push(stripDirectives(item, names))
    }
    return out
  }
  const out: AstNode = {}
  for (const [key, value] of Object.entries(node as AstNode)) {
    if (key === 'directives' && Array.isArray(value)) {
      out[key] = value.filter((d: unknown) => !isDirective(d) || !names.has(d.name?.value ?? ''))
      continue
    }
    out[key] = stripDirectives(value, names)
  }
  return out
}

type QueryDocument = Operation['query']

const UNMASK = new Set(['_unmask'])
const stripUnmaskDirectives = (query: QueryDocument): QueryDocument =>
  stripDirectives(query, UNMASK) as QueryDocument

const anilistExchange = mapExchange({
  onOperation (operation) {
    if (operation.kind === 'teardown') return operation
    return { ...operation, query: stripUnmaskDirectives(operation.query) }
  }
})

interface ViewerData { viewer: ResultOf<typeof Viewer>['Viewer'], token: string, expires: string }

// eslint-disable-next-line @typescript-eslint/no-invalid-void-type
export const storagePromise = Promise.withResolvers<void>()
export const storage = makeDefaultStorage({
  idbName: 'anilist-cache-v2',
  onCacheHydrated: () => storagePromise.resolve(),
  maxAge: 21 // The maximum age of the persisted data in days
})

indexedDB.deleteDatabase('anilist-cache-v1') // old version

debug('Loading urql client')
storagePromise.promise.finally(() => debug('Graphcache storage initialized'))

let purgeScheduled = false
function purgeStaleEntries () {
  if (purgeScheduled) return
  purgeScheduled = true

  const run = () => {
    if (navigator.onLine) storage.purgeStaleEntries().catch(error => debug('Failed to purge stale cache entries', error))
  }

  if (typeof requestIdleCallback === 'function') {
    requestIdleCallback(run, { timeout: 120_000 })
  } else {
    setTimeout(run, 5_000)
  }
}

export default new class URQLClient extends Client {
  // limiter = new Bottleneck({
  //   reservoir: Infinity,
  //   reservoirRefreshAmount: Infinity,
  //   reservoirRefreshInterval: 60_000,
  //   maxConcurrent: 10,
  //   minTime: 100
  // })

  error = writable<CombinedError | undefined>(undefined)

  // handleRequest = this.limiter.wrap<Response, RequestInfo | URL, RequestInit | undefined>(fetch)

  setSession (token: string, expires: string, viewer = this.viewer.value?.viewer ?? null, persist = false) {
    this.viewer.value = { viewer, token, expires }
    if (persist) localStorage.setItem('ALViewer', JSON.stringify(this.viewer.value))
  }

  async token () {
    debug('Requesting Anilist token')
    const redirect = 'hayase://authorize'
    const state = crypto.randomUUID().replaceAll('-', '')
    const clientID = get(anilistClientID)
    const clientSecret = (get(anilistClientSecret) ?? '').trim()
    if (!clientSecret) throw new Error('AniList Client Secret is required. Set it in Settings > Accounts > AniList.')
    // AniList only supports the authorization code grant with a client
    // secret; its implicit and PKCE flows are not usable.
    const response = await native.authAL(
      `https://anilist.co/api/v2/oauth/authorize?response_type=code&client_id=${clientID}&state=${state}&redirect_uri=${encodeURIComponent(redirect)}`
    ) as unknown as { code?: string, state?: string, access_token?: string, expires_in?: string | number, token_type?: string, error?: string, error_description?: string }

    if (response?.error) throw new Error(response.error_description || response.error)
    const returnedState = response?.state
    if (returnedState && returnedState !== state) throw new Error('AniList OAuth state mismatch')

    let token: string | undefined
    let expiresIn: number | undefined
    if (response?.access_token) {
      token = response.access_token
      expiresIn = Number.parseInt(String(response.expires_in ?? ''), 10)
    } else {
      const code = response?.code
      if (!code) throw new Error('AniList authorization was cancelled')
      const tokenRes = await fetch('https://anilist.co/api/v2/oauth/token', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
        body: JSON.stringify({
          grant_type: 'authorization_code',
          client_id: clientID,
          client_secret: clientSecret,
          redirect_uri: redirect,
          code
        })
      })
      const data = await tokenRes.json().catch(() => ({}))
      if (!tokenRes.ok || data.error || !data.access_token) {
        throw new Error(data.error_description || data.error || `AniList token exchange failed (${tokenRes.status})`)
      }
      token = data.access_token
      expiresIn = Number.parseInt(String(data.expires_in ?? ''), 10)
    }
    if (!token) throw new Error('AniList did not return an access token')
    const expires = '' + (Date.now() + (typeof expiresIn === 'number' && Number.isFinite(expiresIn) ? expiresIn : 3600) * 1000)
    this.setSession(token, expires)
    return { token, expires }
  }

  async auth (oauth = this.token()) {
    debug('Authenticating Anilist')
    const { token, expires } = await oauth
    // Update the auth exchange before querying so this request (and any
    // concurrent requests) use the fresh token instead of the expired one.
    this.setSession(token, expires)
    const viewerRes = await this.query(Viewer, {}, { fetchOptions: { headers: { Authorization: `Bearer ${token}` } } })
    if (!viewerRes.data?.Viewer) throw new Error(viewerRes.error?.message || 'Failed to fetch viewer data')

    let viewer = viewerRes.data.Viewer
    debug('Anilist viewer data', viewer)

    const lists = viewer.mediaListOptions?.animeList?.customLists ?? []
    // Compatibility: existing accounts already have this list; do not rebrand it
    // without a migration. See documentation/REBRAND_PLAN.md.
    if (!lists.includes('Watched using Hayase')) {
      const updated = await this.mutation(UpdateUser, { lists: [...lists, 'Watched using Hayase'] })
      if (updated.data?.UpdateUser) viewer = updated.data.UpdateUser
    }
    this.setSession(token, expires, viewer, true)
  }

  async logout () {
    debug('Logging out from Anilist')
    await storage.clear()
    localStorage.removeItem('ALViewer')
    native.restart()
  }

  viewer = writable<ViewerData | undefined>(safeLocalStorage('ALViewer'))

  constructor () {
    super({
      url: 'https://graphql.anilist.co',
      preferGetMethod: false,
      // fetch: (req: RequestInfo | URL, opts?: RequestInit) => this.handleRequest(req, opts),
      exchanges: [
        anilistExchange,
        refocusExchange({ minimumTime: 60_000 }),
        cacheOnErrorExchange(),
        retryExchange({
          initialDelayMs: 100,
          maxDelayMs: 60_000,
          randomDelay: false,
          maxNumberAttempts: Infinity,
          retryIf: e => {
            if (e.graphQLErrors[0]?.originalError?.message === 'validation') return false
            return true
          }
        }),
        offlineExchange({
          schema,
          storage,
          updates: {
            Mutation: {
              ToggleFavourite (result: ResultOf<typeof ToggleFavourite>, args, cache) {
                debug('cache update ToggleFavourite', result, args)
                const connection = args.mangaId != null ? result.ToggleFavourite?.manga : result.ToggleFavourite?.anime
                if (!connection?.nodes) return result
                const id = (args.mangaId ?? args.animeId) as number

                // The result only lists the first page of favourites, so a missing ID does not mean "removed".
                // Flip the cached value instead. The optimistic layer is cleared before the real result is applied.
                const fragment = gql('fragment Med on Media {id, isFavourite}')
                const previous = cache.readFragment(fragment, { id, __typename: 'Media' })
                cache.writeFragment(fragment, { id, isFavourite: !previous?.isFavourite })
              },
              DeleteMediaListEntry: (result: ResultOf<typeof DeleteEntry>, { id }, cache) => {
                debug('cache update DeleteMediaListEntry', result, id)
                // Urql still invokes cache updates for failed mutations; only remove
                // the entry once the server confirms the deletion.
                if (!result.DeleteMediaListEntry?.deleted) return
                const viewerId = this.viewer.value?.viewer?.id
                // anime and manga lists are cached separately
                for (const variables of [{ id: viewerId }, { id: viewerId, type: 'MANGA' as const }]) {
                  cache.updateQuery({ query: UserLists, variables }, data => {
                    debug('cache update DeleteMediaListEntry, UserLists', data)
                    for (const collection of [data?.MediaListCollection, data?.completed]) {
                      for (const list of collection?.lists ?? []) {
                        if (list?.entries) list.entries = list.entries.filter(entry => entry?.id !== id)
                      }
                    }
                    return data
                  })
                }
              },
              SaveMediaListEntry: (result: ResultOf<typeof Entry>, _args, cache) => {
                debug('cache update SaveMediaListEntry', result)
                const entry = result.SaveMediaListEntry
                debug('SaveMediaListEntry entry', entry)
                const mediaId = entry?.mediaId ?? _args.mediaId as number
                if (!mediaId || !entry) return
                // the optimistic result has no media type, so fall back to the cached one
                const type = entry.media?.type ?? cache.readFragment(gql('fragment MediaType on Media {id, type}'), { id: mediaId, __typename: 'Media' })?.type
                const id = this.viewer.value?.viewer?.id
                cache.updateQuery({ query: UserLists, variables: type === 'MANGA' ? { id, type } : { id } }, data => {
                  debug('cache update SaveMediaListEntry, UserLists', data)
                  if (!data?.MediaListCollection?.lists || !data.completed?.lists) return data
                  const lists = [...data.MediaListCollection.lists, ...data.completed.lists]

                  const status =
                    result.SaveMediaListEntry?.status ??
                    lists.find(l => l?.status && l.entries?.find(e => e?.media?.id === mediaId))?.status ??
                    'PLANNING'
                  debug('status', status)

                  // the completed list is in its own collection
                  const target = status === 'COMPLETED' ? data.completed.lists : data.MediaListCollection.lists
                  if (!target.some(l => l?.status === status)) {
                    // a new list needs a typename, or graphcache cannot write it and drops the entry
                    const list = { status, entries: [], __typename: 'MediaListGroup' }
                    target.push(list)
                    lists.push(list)
                  }

                  for (const list of lists) {
                    if (!list) continue
                    // remove old
                    list.entries = list.entries?.filter(entry => entry?.mediaId !== mediaId) ?? []
                    // @ts-expect-error gql infer types, add new
                    if (list.status === status) list.entries.unshift({ ...entry, __typename: 'MediaList', media: { id: mediaId, __typename: 'Media' } })
                  }
                  debug('lists', lists)

                  return data
                })
              },
              SaveThreadComment: (_result, args, cache, _info) => {
                debug('cache update SaveThreadComment', args)
                if (_info.variables.rootCommentId) {
                  const id = _info.variables.rootCommentId as number
                  cache.invalidate({
                    __typename: 'ThreadComment',
                    id
                  })
                } else {
                  cache.invalidate('ThreadComment')
                }
              },
              DeleteThreadComment: (_result, args, cache, _info) => {
                debug('cache update DeleteThreadComment', args)
                const id = (_info.variables.rootCommentId ?? args.id) as number
                cache.invalidate({
                  __typename: 'ThreadComment',
                  id
                })
              }
            }
          },
          resolvers: {
            Query: {
              Media: (parent, { id }) => ({ __typename: 'Media', id }),
              MediaList: (parent, { id }) => ({ __typename: 'MediaList', id }),
              Thread: (parent, { id }) => ({ __typename: 'Thread', id }),
              ThreadComment: (parent, { id }) => ({ __typename: 'ThreadComment', id })
            },
            Media: {
              // isFavourite is non-null, so a partially cached Media makes the whole query read fail
              isFavourite: (parent, _args, cache, info) => cache.resolve(info.parentKey, 'isFavourite') ?? false
            }
          },
          optimistic: {
            ToggleFavourite ({ animeId, mangaId }, cache, info) {
              debug('optimistic ToggleFavourite', animeId ?? mangaId)
              const id = (animeId ?? mangaId) as number
              const media = cache.readFragment(FullMedia, { id, __typename: 'Media' })
              info.partial = true

              const nodes = media?.isFavourite ? [] : [{ id, __typename: 'Media' }]
              if (mangaId != null) {
                return {
                  manga: {
                    nodes,
                    __typename: 'MediaConnection'
                  },
                  __typename: 'Favourites'
                }
              }
              return {
                anime: {
                  nodes,
                  __typename: 'MediaConnection'
                },
                __typename: 'Favourites'
              }
            },
            DeleteMediaListEntry () {
              debug('optimistic DeleteMediaListEntry')
              return { deleted: true, __typename: 'Deleted' }
            },
            SaveMediaListEntry (args, _cache, info) {
              debug('optimistic SaveMediaListEntry', args)
              info.partial = true

              return {
                id: Math.random() * -1e9 | 0,
                // TODO: I think customlists are wrong
                ...args,
                customLists: (args.customLists as string[])?.map(name => ({ enabled: true, name })),
                media: { id: args.mediaId, __typename: 'Media' },
                __typename: 'MediaList'
              }
            },
            ToggleLikeV2 ({ id, type }, cache, info) {
              debug('optimistic ToggleLikeV2', id, type)
              const threadOrCommentId = id as number
              const likable = type as 'THREAD' | 'THREAD_COMMENT' | 'ACTIVITY' | 'ACTIVITY_REPLY'

              const typename = likable === 'THREAD' ? 'Thread' : 'ThreadComment'

              const likableUnion = cache.readFragment(likable === 'THREAD' ? ThreadFrag : CommentFrag, { id: threadOrCommentId, __typename: typename })

              if (!likableUnion) return null
              debug('optimistic ToggleLikeV2 likableUnion', likableUnion)

              info.partial = true

              return {
                id: threadOrCommentId,
                isLiked: !likableUnion.isLiked,
                likeCount: likableUnion.likeCount + (likableUnion.isLiked ? -1 : 1),
                __typename: typename
              }
            }
          },
          keys: {
            FuzzyDate: () => null,
            PageInfo: () => null,
            Page: () => null,
            MediaTitle: () => null,
            MediaCoverImage: () => null,
            AiringSchedule: () => null,
            MediaListCollection: () => null,
            // not keyed by status, or anime and manga lists would overwrite each other
            MediaListGroup: () => null,
            UserAvatar: () => null,
            UserOptions: () => null,
            UserStatisticTypes: () => null,
            UserGenreStatistic: () => null,
            UserStatistics: () => null,
            MediaListOptions: () => null,
            MediaListTypeOptions: () => null,
            MediaTag: () => null
          }
        }),
        authExchange(async utils => {
          return {
            addAuthToOperation: (operation) => {
              if (!this.viewer.value) return operation
              return utils.appendHeaders(operation, {
                Authorization: `Bearer ${this.viewer.value.token}`
              })
            },
            didAuthError (error, _operation) {
              return error.graphQLErrors.some(e => e.message === 'Invalid token')
            },
            refreshAuth: async () => {
              const { token, expires } = await this.token()
              this.setSession(token, expires, this.viewer.value?.viewer ?? null, true)
            },
            willAuthError: () => {
              if (!this.viewer.value?.expires) return false
              return parseInt(this.viewer.value.expires) < Date.now()
            }
          }
        }),
        ({ forward }) => ops$ => pipe(
          ops$,
          forward,
          tap(({ data, error, stale }) => {
            // only a fresh, successful response proves the API can give the data back, an offline session must keep the entries it cannot download again
            if (data && !error && !stale && navigator.onLine) purgeStaleEntries()

            this.error.set(error)
          })
        ),
        fetchExchange
      ],
      requestPolicy: 'cache-and-network'
    })
  }
}()
