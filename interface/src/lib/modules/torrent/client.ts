import Debug from 'debug'
import parseTorrent from 'parse-torrent'
import { writable } from 'simple-store-svelte'
import { derived, get } from 'svelte/store'
import { persisted } from 'svelte-persisted-store'
import { toast } from 'svelte-sonner'

import client from '../auth/client'
import { classifyDiskSpace, DISK_LOW_THRESHOLD, showDiskWarning } from '../diskSpace'
import { extensions, type WebSeedFile } from '../extensions'
import native from '../native'
import { addTorrentWithFolder } from '../nativeExtras'
import { cancelPlayerLoading } from '../playerLoading'
import { settings, SUPPORTS } from '../settings'
import { w2globby } from '../w2g/lobby'

import { animeFolderName } from './storage'

import type { Media } from '../anilist'
import type { TorrentFile, TorrentInfo } from 'native'

import { fastPrettyBytes } from '#lib/utils'

const debug = Debug('ui:torrent-client')

function showError (message: string, error: unknown, id?: string) {
  console.error(error)
  toast.error(message, {
    description: error instanceof Error ? error.message : 'Unknown error',
    duration: 15_000,
    id
  })
}

function warnLowDiskSpace (space: number) {
  if (classifyDiskSpace(space) === 'ok') return
  toast.warning('Low disk space', {
    id: 'low-disk-space',
    description: `${fastPrettyBytes(space)} available, 1GB is the recommended minimum. Consider freeing up some space otherwise issues may occur.`,
    duration: 15_000
  })
}

/** Refuse new downloads below the dangerous threshold and warn below 1 GB. */
async function checkDiskSpaceBeforeDownload () {
  const space = await native.checkAvailableSpace().catch(() => null)
  if (space === null) return
  if (classifyDiskSpace(space) === 'critical') {
    showDiskWarning(space)
    throw new Error('Not enough disk space')
  }
  warnLowDiskSpace(space)
}

const defaultTorrentInfo: TorrentInfo = {
  name: '',
  progress: 0,
  size: { total: 0, downloaded: 0, uploaded: 0 },
  speed: { down: 0, up: 0 },
  time: { remaining: 0, elapsed: 0 },
  peers: { seeders: 0, leechers: 0, wires: 0 },
  pieces: { total: 0, size: 0 },
  hash: ''
}

const defaultProtocolStatus = { dht: false, lsd: false, pex: false, nat: false, forwarding: false, persisting: false, streaming: false }

export const server = new class ServerClient {
  last = persisted<{ media: Media, id: string, episode: number } | null>('last-torrent', null)
  active = writable<Promise<{ media: Media, id: string, episode: number, files: TorrentFile[] } | null>>()
  hasActive = writable(false)
  /** Changes on every close, so the next open mounts a fresh player. */
  session = writable(0)
  downloaded = writable(new Set<string>())
  _inflight = new Map<string, Promise<{ media: Media, id: string, episode: number, files: TorrentFile[] }>>()
  _playGeneration = 0
  _backgroundInflight = new Map<string, Promise<TorrentFile[]>>()

  stats = this._timedSafeStore(defaultTorrentInfo, native.torrentInfo, SUPPORTS.isUnderPowered ? 3000 : 1000)

  protocol = this._timedSafeStore(defaultProtocolStatus, native.protocolStatus)

  peers = this._timedSafeStore([], native.peerInfo)

  activeTorrents = this._timedSafeStore([], native.activeTorrents, undefined, true)

  files = this._timedSafeStore([], native.fileInfo)

  trackers = derived(this._timedSafeStore({}, native.trackers, 120_000), ($trackers) => Object.entries($trackers).map(([announce, trackers]) => ({ announce, ...trackers })))

  library = this._timedSafeStore([], native.library, 120_000, true)

  _timedSafeStore<T> (defaultData: T, fn: (id: string) => Promise<T>, duration = SUPPORTS.isUnderPowered ? 15000 : 5000, skipActive = false) {
    return writable<T>(defaultData, set => {
      let listener = 0

      const nextDelay = (hasActive: boolean) => {
        if (typeof document !== 'undefined' && document.visibilityState === 'hidden') {
          return Math.max(duration, 5000)
        }
        if (!skipActive && !hasActive) {
          return Math.max(duration, 5000)
        }
        return duration
      }

      const update = async () => {
        let hasActive = skipActive
        try {
          if (typeof document === 'undefined' || document.visibilityState !== 'hidden') {
            if (skipActive) {
              set(await fn(''))
            } else {
              const id = (await get(this.active))?.id
              hasActive = !!id
              if (id) set(await fn(id))
            }
          }
        } catch (error) {
          showError('Failed to update torrent client data', error, 'torrent-client-update')
        }
        listener = setTimeout(update, nextDelay(hasActive))
      }

      update()
      return () => clearTimeout(listener)
    })
  }

  constructor () {
    const last = get(this.last)
    if (last?.id && last.media) {
      this.playHash(last.id, last.media, last.episode)
      debug('restored last torrent', last.id, last.media.title?.userPreferred, last.episode)
    }

    let lastProgress = -1
    this.stats.subscribe((stats) => {
      if (stats.progress !== lastProgress) {
        lastProgress = stats.progress
        native.downloadProgress(stats.progress)
      }
    })

    this.cachedTorrents().catch(error => showError('Failed to load cached torrents', error))
  }

  async updateLibrary () {
    const library = await native.library()
    this.downloaded.value = new Set(library.map(({ hash }) => hash))
    this.library.value = library
  }

  async cachedTorrents () {
    debug('fetching cached torrents')
    this.downloaded.value = new Set(await native.cachedTorrents())
  }

  /** Stop the current player/miniplayer without deleting downloaded data. */
  close () {
    this._playGeneration += 1
    // a load started before this close must never be reused by a later play
    this._inflight.clear()
    this.session.value = this._playGeneration
    this.hasActive.value = false
    this.active.value = Promise.resolve(null)
    this.last.set(null)
    cancelPlayerLoading()
  }

  playHash (infoHash: string, media: Media, episode: number, torrent: string | ArrayBufferView = infoHash) {
    if (!media || !infoHash) return
    const key = `${infoHash}:${media.id}:${episode}`
    const existing = this._inflight.get(key)
    if (existing) {
      debug('reusing in-flight torrent', infoHash, media.id, episode)
      this.last.set({ id: infoHash, media, episode })
      client.setInitialState(media, episode)
      this.hasActive.value = true
      this.active.value = existing
      w2globby.value?.mediaChange({ episode, mediaId: media.id, torrent: infoHash })
      return existing
    }
    debug('playing torrent', infoHash, media.id, episode)
    this.last.set({ id: infoHash, media, episode })
    client.setInitialState(media, episode)
    const load = this._loadTorrent(infoHash, torrent, media, episode)
    this._inflight.set(key, load)
    const cleanup = () => {
      if (this._inflight.get(key) === load) this._inflight.delete(key)
    }
    load.then(cleanup, cleanup)
    load.catch(error => {
      showError('Failed to load torrent', error)
      if (this.active.value === load) this.hasActive.value = false
    })
    this.hasActive.value = true
    this.active.value = load
    w2globby.value?.mediaChange({ episode, mediaId: media.id, torrent: infoHash })
    return load
  }

  async playIdentifier (identifier: ArrayBufferView | string, media: Media, episode: number) {
    if (!media || !identifier) return
    debug('playing torrent file', identifier, media.id, episode)
    const generation = this._playGeneration
    let infoHash: string
    try {
      ({ infoHash } = await (parseTorrent(identifier) as Promise<{ infoHash: string }>))
    } catch (error) {
      showError('Failed to parse torrent', error)
      throw error
    }
    if (generation !== this._playGeneration) return
    return await this.playHash(infoHash, media, episode, identifier)
  }

  async ensureDiskSpace () {
    await checkDiskSpaceBeforeDownload()
  }

  async backgroundDownload (infoHash: string, mediaID: number, episode: number, torrent: string | ArrayBufferView = infoHash, media?: Media) {
    if (!infoHash) return
    const key = `${infoHash}:${mediaID}:${episode}`
    const existing = this._backgroundInflight.get(key)
    if (existing) {
      debug('reusing in-flight background download', infoHash, mediaID, episode)
      return await existing
    }
    debug('downloading torrent in background', infoHash, mediaID, episode)
    const task = (async () => {
      await checkDiskSpaceBeforeDownload()
      const files = await addTorrentWithFolder(torrent, mediaID, episode, true, media ? animeFolderName(media) : null)
      this.downloaded.value.add(infoHash)
      return files
    })()
    this._backgroundInflight.set(key, task)
    const cleanup = () => {
      if (this._backgroundInflight.get(key) === task) this._backgroundInflight.delete(key)
    }
    task.then(cleanup, cleanup)
    return await task
  }

  async removeBackgroundDownloads (hashes: string[]) {
    await native.removeBackgroundTorrents(hashes)
  }

  async _loadTorrent (infoHash: string, torrent: string | ArrayBufferView, media: Media, episode: number) {
    await checkDiskSpaceBeforeDownload()
    const result = { id: infoHash, media, episode, files: await addTorrentWithFolder(torrent, media.id, episode, false, animeFolderName(media)) }
    debug('torrent play result', result)

    if (get(this.last)?.id === infoHash) this.last.set({ id: infoHash, media, episode })
    this.downloaded.value.add(infoHash)

    this._addNZBs(infoHash, media, episode, result.files.map(({ name }) => name))
      .catch(error => showError('Failed to query NZB extensions', error))
    this._addHTTPWebSeeds(infoHash, media, episode, result.files.map(({ name, id }) => ({ name, index: id })))
      .catch(error => showError('Failed to query HTTP webseed extensions', error))

    native.checkAvailableSpace()
      .then(space => {
        if (space < DISK_LOW_THRESHOLD) warnLowDiskSpace(space)
      })
      .catch(error => showError('Failed to check available disk space', error))

    return result
  }

  async _addNZBs (hash: string, media: Media, episode: number, fileInfo: string | string[]) {
    const set = get(settings)
    if (!set.nzbDomain || !set.nzbLogin || !set.nzbPassword || !set.nzbPort || !set.nzbPoolSize) return

    const { name, progress } = await native.torrentInfo(hash)

    if (progress === 1) return

    for (const nzb of await extensions.nzbQuery(hash, media, episode, fileInfo, name)) {
      try {
        await native.createNZB(hash, nzb)
      } catch (e) {
        showError('Failed to add NZB', e)
      }
    }
  }

  async _addHTTPWebSeeds (hash: string, media: Media, episode: number, files: WebSeedFile | WebSeedFile[]) {
    const { name, progress } = await native.torrentInfo(hash)

    if (progress === 1) return

    for (const webseed of await extensions.webSeedQuery(hash, media, episode, files, name)) {
      try {
        await native.createHTTPWebSeed(hash, webseed.url, webseed.authorization, webseed.index, webseed.rateLimit)
      } catch (e) {
        showError('Failed to add HTTP webseed', e)
      }
    }
  }
}()

if (typeof requestIdleCallback !== 'undefined') {
  requestIdleCallback(() => {
    get(server.library)
  }, { timeout: 120_000 })
}
