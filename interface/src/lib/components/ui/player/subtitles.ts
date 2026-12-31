import JASSUB from 'jassub'
import modernWasmUrl from 'jassub/dist/wasm/jassub-worker-modern.wasm?url'
import wasmUrl from 'jassub/dist/wasm/jassub-worker.wasm?url'
import workerUrl from 'jassub/dist/worker/worker.js?worker&url'
import { writable } from 'simple-store-svelte'
import { get } from 'svelte/store'
import { toast } from 'svelte-sonner'

import type { ResolvedFile } from './resolver'
import type { MediaInfo } from './util'
import type { ASSStyle } from 'jassub/dist/worker/util'
import type { SubtitleTrack, TorrentFile } from 'native'

import { extensions } from '#lib/modules/extensions'
import native from '#lib/modules/native'
import { type defaults, settings } from '#lib/modules/settings'
import { cacheKey, colorTags, EXTRA_LANGUAGES, type ExtraLanguage, fillCache, fromPlayhead, missingLanguages, normalizeLanguage, readCache, restoreTags, splitEvent, stripTags, writeCache } from '#lib/modules/torrent/translate'
import { fontRx, subRx, subtitleExtensions, toTS } from '#lib/utils'

const defaultHeader = `[Script Info]
Title: English (US)
ScriptType: v4.00+
WrapStyle: 0
PlayResX: 1920
PlayResY: 1080
ScaledBorderAndShadow: yes

[V4+ Styles]
Format: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding
Style: Default, Roboto Medium,52,&H00FFFFFF,&H00FFFFFF,&H00000000,&H00000000,0,0,0,0,100,100,0,0,1,2.6,0,2,20,20,46,1
[Events]
Format: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text

`

const STYLE_OVERRIDES: Record<typeof defaults.subtitleStyle, Pick<ASSStyle, 'FontName' |'Spacing' | 'ScaleX'>> = {
  none: {
    FontName: 'Roboto Medium',
    Spacing: 0,
    ScaleX: 1
  },
  gandhisans: {
    FontName: 'Gandhi Sans',
    Spacing: 0.2,
    ScaleX: 0.98
  },
  notosans: {
    FontName: 'Noto Sans',
    Spacing: 0,
    ScaleX: 0.99
  },
  roboto: {
    FontName: 'Roboto Medium',
    Spacing: 0,
    ScaleX: 1
  }
}

const AVAILABLE_FONTS = {
  'Roboto Medium': '/Roboto.woff2',
  'Gandhi Sans': '/GandhiSans-Bold.woff2',
  'Noto Sans': '/NotoSans-Bold.woff2',
  'Noto Sans JP Bold': '/NotoSansJP.woff2',
  'Noto Sans KR Bold': '/NotoSansKR.woff2',
  'Noto Sans HK': '/NotoSansHK.woff2'
}

const LANGUAGE_OVERRIDES: Record<string, string> = {
  jpn: 'Noto Sans JP Bold',
  kor: 'Noto Sans KR Bold',
  chi: 'Noto Sans HK',
  ja: 'Noto Sans JP Bold',
  ko: 'Noto Sans KR Bold',
  zh: 'Noto Sans HK'
}

function detectCJKLanguage (str: string) {
  const japaneseRegex = /[\u3040-\u309f\u30a0-\u30ff]/
  const koreanRegex = /[\uac00-\ud7af\u1100-\u11ff\u3130-\u318f\ua960-\ua97f\ud7b0-\ud7ff]/
  const chineseRegex = /[\u4e00-\u9fff\u3400-\u4dbf]/

  for (let i = 0; i < str.length; i += 10000) {
    const chunk = str.slice(i, i + 10000)

    if (japaneseRegex.test(chunk)) return 'jpn'
    if (koreanRegex.test(chunk)) return 'kor'
    if (chineseRegex.test(chunk)) return 'chi'
  }

  return null
}

// auto translated tracks are numbered from here, above embedded (< 1000) and external (< 2000) ones
const SYNTHETIC_TRACK = 2000
// a torrent which only just started can't serve the track list yet, so it's asked for again for 2 minutes
const TRACK_RETRIES = 24
const TRACK_RETRY_DELAY = 5000
// ASS event lines have this many commas before the text, in a streamed chunk and in a file
const CHUNK_COMMAS = 8
const FILE_COMMAS = 9

interface SyntheticTrack {
  source: number
  language: ExtraLanguage
  cache: Map<string, string>
  key: string
  rendered: Set<string>
  failed: boolean
}

function assTime (time: string) {
  const [h = 0, m = 0, s = 0] = time.split(':').map(Number)
  return (h * 3600 + m * 60 + s) * 1000
}

// undefined while the line isn't translated yet
function translateEvent (event: string, commas: number, cache: Map<string, string>) {
  const [head, body] = splitEvent(event, commas)
  const { prefix, lines, drawing } = stripTags(body)
  if (drawing || lines.every(l => !l)) return event
  if (lines.some(l => l && !cache.has(l))) return
  return head + restoreTags(prefix, lines.map(l => cache.get(l) ?? ''))
}

let lastSelectedTrack: SubtitleTrack | undefined

interface StoredSubtitleTrack {
  language?: string
  name?: string
  number?: number
}

const SUBTITLE_MEMORY_PREFIX = 'hayase:subtitle-track:'

function loadSubtitleTrack (mediaId: number | string | undefined): StoredSubtitleTrack | undefined {
  if (mediaId === undefined || mediaId === null) return
  try {
    const raw = localStorage.getItem(SUBTITLE_MEMORY_PREFIX + mediaId)
    if (!raw) return
    const parsed = JSON.parse(raw) as StoredSubtitleTrack
    return parsed && typeof parsed === 'object' ? parsed : undefined
  } catch {
    return undefined
  }
}

function saveSubtitleTrack (mediaId: number | string | undefined, track: SubtitleTrack) {
  if (mediaId === undefined || mediaId === null) return
  try {
    const stored: StoredSubtitleTrack = {
      language: track.language,
      name: track.name,
      number: track.number
    }
    localStorage.setItem(SUBTITLE_MEMORY_PREFIX + mediaId, JSON.stringify(stored))
  } catch {}
}

export default class Subtitles {
  video?: HTMLVideoElement
  canvas?: HTMLCanvasElement
  selected: ResolvedFile
  fonts: string[]
  jassub: JASSUB | null = null
  current = writable<number | string>(-1)
  set = get(settings)
  mediaId: number | string | undefined
  preferredTrack: StoredSubtitleTrack | undefined

  _tracks = writable<Record<number | string, { events: Map<string, { text: string, time: number, duration: number }>, meta: SubtitleTrack }>>({})
  _autoSelected = false
  _adopted: number | undefined
  _retryTimer: ReturnType<typeof setTimeout> | undefined

  synthetic = new Map<number, SyntheticTrack>()
  audioLanguage = normalizeLanguage(this.set.audioLanguage)
  _queue = Promise.resolve()
  _voiceSynced = false
  _warned = false
  _destroyed = false
  _detectTimer: ReturnType<typeof setTimeout> | undefined
  _translateTimer: ReturnType<typeof setTimeout> | undefined
  _unsubscribe: (() => void) | undefined

  constructor (video: HTMLVideoElement | undefined, otherFiles: TorrentFile[], mediaInfo: MediaInfo, canvas?: HTMLCanvasElement) {
    this.video = video
    this.canvas = canvas
    this.selected = mediaInfo.file
    this.fonts = [...otherFiles.filter(file => fontRx.test(file.name)).map(file => file.url)]
    this.mediaId = mediaInfo.media?.id
    this.preferredTrack = loadSubtitleTrack(this.mediaId)

    this.current.subscribe(value => {
      this.selectCaptions(value)
    })

    let voice = ''
    this._unsubscribe = settings.subscribe(set => {
      this._applyStyleOverride(set.subtitleStyle)
      const next = [set.subtitleFollowVoice, set.subtitleVoiceStartColor, set.subtitleVoiceEndColor, set.subtitleExtraLanguages.join()].join('|')
      const changed = voice && voice !== next
      voice = next
      this.set = set
      if (!changed) return
      this.scheduleDetection()
      // redraw with the new colors
      if (this.current.value !== -1) this.selectCaptions(this.current.value, false)
    })

    const subFiles = otherFiles.filter(({ name }) => subRx.test(name))

    const fetchAndLoad = async (file: { url: string, name?: string, language?: string }) => {
      const res = await fetch(file.url)
      const blob = await res.blob()
      await this.addSingleSubtitleFile(new File([blob], file.name ?? new URL(file.url).pathname.split('/').pop() ?? file.url), file.language)
    }

    extensions.subtitlesQuery(mediaInfo.media, mediaInfo.episode).then(async results => {
      for (const { url, language } of results) {
        await fetchAndLoad({ url, language })
      }
    })

    if (subFiles.length === 1) {
      fetchAndLoad(subFiles[0]!)
    } else if (subFiles.length > 1) {
      const videoName = mediaInfo.file.name.substring(0, mediaInfo.file.name.lastIndexOf('.')) || mediaInfo.file.name
      for (const file of subFiles) {
        if (file.name.includes(videoName)) {
          fetchAndLoad(file)
        }
      }
    }

    const loadTracks = async (attempt = 0): Promise<void> => {
      const tracklist = await native.tracks(this.selected.hash, this.selected.id)
      if (this._destroyed) return
      if (!tracklist.length) {
        if (attempt < TRACK_RETRIES) this._retryTimer = setTimeout(() => { loadTracks(attempt + 1).catch(console.error) }, TRACK_RETRY_DELAY)
        if (attempt) return
      }

      for (const track of tracklist) {
        const newtrack = this.track(track.number)
        // cues which arrived before the metadata were assumed to be ASS
        const early = !newtrack.meta.header
        if (track.header?.startsWith('[Script Info]')) track.type = 'ass'
        track.header ??= defaultHeader
        newtrack.meta = track
        if (early && track.type !== 'ass') {
          let index = 0
          for (const [key, event] of newtrack.events) newtrack.events.set(key, this.constructSub(event, true, index++))
        }
      }
      this._tracks.set(this._tracks.value)
      // the fonts come from the same metadata, so they were missed too
      if (attempt) loadAttachments()
      await this.initSubtitleRenderer()
      this.scheduleDetection()

      // on a late load, only redraw a track which was picked in the meantime
      const current = this.current.value
      if (attempt && current !== -1 && Number(current) !== this._adopted) return await this.selectCaptions(current, false)

      if (!this.set.subtitleLanguage) return // if lang set to none dont autoselect

      const tracks = Object.entries(this._tracks.value)

      if (!tracks.length) return
      if (tracks.length === 1) return await this.selectCaptions(tracks[0]![0])

      const audioLanguage = this.set.audioLanguage

      const selectDesired = async (filteredTracks: typeof tracks) => {
        if (filteredTracks.length === 1) return await this.selectCaptions(filteredTracks[0]![0])

        const [desired] =
          // forced for the curent audio lang
          filteredTracks.find(([_, { meta }]) => {
            return meta.language === audioLanguage && meta.forced
          }) ??
          // non-forced for not the current audio lang
          filteredTracks.find(([_, { meta }]) => {
            return meta.language !== audioLanguage && !meta.forced
          }) ??
          // default
          filteredTracks.find(([_, { meta }]) => meta.default) ??
          filteredTracks[0]!

        return await this.selectCaptions(desired)
      }

      const matchesLast = lastSelectedTrack && tracks.filter(([_, { meta }]) => meta.language === lastSelectedTrack!.language && meta.name === lastSelectedTrack!.name)

      const preferred = this.preferredTrack
      if (preferred && (preferred.language !== undefined || preferred.name !== undefined)) {
        const matchesPreferred = tracks.filter(([_, { meta }]) =>
          (preferred.language === undefined || meta.language === preferred.language) &&
          (preferred.name === undefined || meta.name === preferred.name)
        )
        if (matchesPreferred.length === 1) return await this.selectCaptions(matchesPreferred[0]![0])
        if (matchesPreferred.length > 1) {
          const sameNumber = matchesPreferred.find(([_, { meta }]) => meta.number === preferred.number)
          if (sameNumber) return await this.selectCaptions(sameNumber[0])
          return await selectDesired(matchesPreferred)
        }
      }

      if (matchesLast?.length) {
        if (matchesLast.length === 1) return await this.selectCaptions(matchesLast[0]![0])

        const matchesLastNumber = matchesLast.find(([_, { meta }]) => meta.number === lastSelectedTrack!.number)
        if (matchesLastNumber) return await this.selectCaptions(matchesLastNumber[0])

        return await selectDesired(matchesLast)
      }

      const wantedLanguages = tracks.filter(([_, { meta }]) => (meta.language ?? 'eng') === this.set.subtitleLanguage)
      if (wantedLanguages.length) {
        return await selectDesired(wantedLanguages)
      }

      const englishFallback = tracks.filter(([_, { meta }]) => (meta.language ?? 'eng') === 'eng')
      if (englishFallback.length) {
        return await selectDesired(englishFallback)
      }

      await this.selectCaptions(tracks[0]![0])
    }

    const loadAttachments = () => {
      native.attachments(this.selected.hash, this.selected.id).then(async attachments => {
        const filtered = attachments.filter(attachment => (fontRx.test(attachment.filename) || attachment.mimetype.toLowerCase().includes('font')) && !this.fonts.includes(attachment.url))
        const urls = filtered.map(a => a.url)
        this.fonts.push(...urls)
        await this.jassub?.ready
        if (this.jassub?._destroyed) return
        await this.jassub?.renderer.addFonts(urls)
      }).catch(console.error)
    }

    const tracks = loadTracks().catch(console.error)

    native.subtitles(this.selected.hash, this.selected.id, async (subtitle, trackNumber) => {
      await tracks
      if (this._destroyed) return
      const { events, meta } = this.track(trackNumber)
      // Metadata can arrive after playback has started on a cold torrent. In
      // that case the track entry is empty, so assume ASS (MKV subtitle blocks
      // already use the libass event format).
      meta.type ??= 'ass'
      const key = subtitle.text + subtitle.duration.toString() + subtitle.time.toString()
      if (events.has(key)) return
      const event = this.constructSub(subtitle, meta.type !== 'ass', events.size)
      events.set(key, event)

      const selected = this.synthetic.get(Number(this.current.value))
      if (selected?.source === trackNumber) this.scheduleTranslation()
      if (events.size === 1) {
        // lists tracks which are only known by their cues so far
        this._tracks.set(this._tracks.value)
        this.scheduleDetection()
      }

      const wasSelected = Number(this.current.value) === trackNumber
      // Adopt the first embedded track that actually produces cues if the track
      // list was empty when playback started.
      if (this.current.value === -1 && this.set.subtitleLanguage && !this._autoSelected) {
        this._autoSelected = true
        this._adopted = trackNumber
        await this.selectCaptions(trackNumber)
        return
      }
      if (wasSelected) {
        await this.jassub?.ready
        if (this.jassub?._destroyed) return
        this.jassub?.renderer.processChunk(this.colorize(event.text, CHUNK_COMMAS, event.duration, meta), event.time, event.duration)
      }
    }).catch(console.error)

    loadAttachments()
  }

  async handleTransfer (e: { dataTransfer?: DataTransfer | null, clipboardData?: DataTransfer | null } & Event) {
    e.preventDefault()
    const promises = [...(e.dataTransfer ?? e.clipboardData)!.items].map(item => {
      const type = item.type
      return new Promise<File>(resolve => item.kind === 'string' ? item.getAsString(text => resolve(new File([text], 'Subtitle.txt', { type }))) : resolve(item.getAsFile()!))
    })

    for (const file of await Promise.all(promises)) {
      if (subRx.test(file.name)) this.addSingleSubtitleFile(file)
    }
  }

  pickFile () {
    const input = document.createElement('input')
    input.type = 'file'
    input.accept = subtitleExtensions.map(ext => '.' + ext).join(',')
    input.multiple = true
    input.addEventListener('change', () => {
      for (const file of input.files ?? []) {
        if (subRx.test(file.name)) this.addSingleSubtitleFile(file)
      }
    })
    input.click()
  }

  async addSingleSubtitleFile (file: File, language?: string) {
    const dot = file.name.lastIndexOf('.')
    // extensionless names, blob: urls and unknown extensions fall through to content sniffing in convertSubText
    const extension = dot === -1 ? '' : file.name.substring(dot + 1).toLowerCase()
    const filename = dot === -1 ? file.name : file.name.slice(0, dot)
    // sub name could contain video name with or without extension, possibly followed by lang, or not.
    const name = (filename.includes(this.selected.name)
      ? filename.replace(this.selected.name, '')
      : filename.replace(this.selected.name.slice(0, this.selected.name.lastIndexOf('.')), '')
    ).replace(/[,._-]/g, ' ').trim()

    const convert = Subtitles.convertSubText(await file.text(), extension)
    if (!convert) {
      console.warn('Unrecognized subtitle format', file.name)
      return
    }
    const { header, type } = convert
    // picked after the await, or files that arrive together all get the same number and overwrite each other
    // lets hope there's no more than 1000 subtitle tracks in a file
    const trackNumber = 1000 + Object.keys(this._tracks.value).length
    const newtrack = this.track(trackNumber)
    newtrack.meta = { type, header, number: trackNumber, name, language: detectCJKLanguage(header) ?? language ?? (name || 'eng'), _compressed: false, default: false, forced: false }
    this._tracks.set(this._tracks.value)
    this.scheduleDetection()
    if (this.current.value === -1) {
      await this.initSubtitleRenderer()
      await this.selectCaptions(trackNumber)
    }
  }

  async initSubtitleRenderer () {
    if (this.jassub) return

    this.jassub = new JASSUB({
      video: this.video,
      canvas: this.canvas!,
      subContent: defaultHeader,
      fonts: this.fonts,
      maxRenderHeight: parseInt(this.set.subtitleRenderHeight) || 0,
      defaultFont: STYLE_OVERRIDES[this.set.subtitleStyle].FontName,
      queryFonts: 'localandremote',
      workerUrl,
      modernWasmUrl,
      wasmUrl,
      availableFonts: AVAILABLE_FONTS
    })

    await this.jassub.ready

    await this._applyStyleOverride(this.set.subtitleStyle)
  }

  lastSubtitleStyle: typeof defaults.subtitleStyle | undefined = undefined
  async _applyStyleOverride (subtitleStyle: typeof defaults.subtitleStyle) {
    if (this.lastSubtitleStyle === subtitleStyle) return
    if (this.jassub) this.lastSubtitleStyle = subtitleStyle
    if (subtitleStyle !== 'none') {
      const overrideStyle: ASSStyle = {
        Name: 'DialogueStyleOverride',
        FontSize: 72,
        PrimaryColour: 0xFFFFFF00,
        SecondaryColour: 0xFF000000,
        OutlineColour: 0,
        BackColour: 0,
        Bold: 1,
        Italic: 0,
        Underline: 0,
        StrikeOut: 0,
        ScaleY: 1,
        Angle: 0,
        BorderStyle: 1,
        Outline: 4,
        Shadow: 0,
        Alignment: 2,
        MarginL: 135,
        MarginR: 135,
        MarginV: 50,
        Encoding: 1,
        treat_fontname_as_pattern: 0,
        Blur: 0,
        Justify: 0,
        ...STYLE_OVERRIDES[subtitleStyle]
      }
      await this.jassub?.renderer.styleOverride(overrideStyle)
      await this.jassub?.renderer.setDefaultFont(overrideStyle.FontName)
    } else {
      await this.jassub?.renderer.disableStyleOverride()
      await this.jassub?.renderer.setDefaultFont('Roboto Medium')
    }
  }

  track (trackNumber: number | string) {
    const tracks = this._tracks.value

    tracks[trackNumber] ??= {
      events: new Map(),
      // @ts-expect-error initializing with empty object
      meta: {},
      styles: {}
    }

    return tracks[trackNumber]!
  }

  constructSub (subtitle: { text: string, time: number, duration: number}, isNotAss: boolean, subtitleIndex: number) {
    if (!isNotAss) {
      subtitle.text = subtitle.text.replace(/\r?\n/g, '')
      return subtitle
    }
    let text = subtitle.text ?? ''
    // converts VTT or other to SSA
    const matches: string[] | null = text.match(/<[^>]+>/g) // create array of all tags
    if (matches) {
      matches.forEach(match => {
        if (match.includes('</')) { // check if its a closing tag
          text = text.replace(match, match.replace('</', '{\\').replace('>', '0}'))
        } else {
          text = text.replace(match, match.replace('<', '{\\').replace('>', '1}'))
        }
      })
    }
    // replace all html special tags with normal ones
    text = text.replace(/&amp;/g, '&').replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&nbsp;/g, '\\h').replace(/\r?\n/g, '\\N')

    // "64,0,Default,,0,0,0,,Hello!"

    return { ...subtitle, text: `${subtitleIndex},0,Default,,0,0,0,,${text}` }
  }

  // `remember` is off for redraws and automatic choices, so they don't replace what was picked by hand
  async selectCaptions (trackNumber: number | string, remember = true) {
    this.current.value = trackNumber

    if (!this.jassub) return

    await this.jassub.ready
    if (trackNumber === -1) {
      await this.jassub.renderer.setTrack(defaultHeader)
      return await this.jassub.resize()
    }

    const track = this._tracks.value[trackNumber]
    if (!track) return

    if (remember) {
      lastSelectedTrack = track.meta
      saveSubtitleTrack(this.mediaId, track.meta)
    }

    const synthetic = this.synthetic.get(Number(trackNumber))
    if (synthetic) {
      synthetic.rendered.clear()
      await this.jassub.renderer.setTrack(this.header(track.meta, synthetic))
      await this.renderTranslated(Number(trackNumber))
      this.translateTrack(Number(trackNumber))
    } else {
      await this.jassub.renderer.setTrack(this.header(track.meta))
      for (const { text, duration, time } of track.events.values()) await this.jassub.renderer.processChunk(this.colorize(text, CHUNK_COMMAS, duration, track.meta), time, duration)
    }
    const lang = track.meta.language
    if (LANGUAGE_OVERRIDES[lang]) {
      const name = LANGUAGE_OVERRIDES[lang]
      await this.jassub.renderer.setDefaultFont(name)
    } else {
      await this.jassub.renderer.setDefaultFont('Roboto Medium')
    }
    await this.jassub.resize()
  }

  // the ASS header of a track, including the cues of subtitle files
  header (meta: SubtitleTrack, synthetic?: SyntheticTrack) {
    const source = synthetic ? this._tracks.value[synthetic.source]?.meta : meta
    const header = source?.header
    if (!header) return defaultHeader
    if (!synthetic && !this.shouldColor(meta)) return header.slice(0, -1)

    return header.split('\n').flatMap(line => {
      if (!line.startsWith('Dialogue:')) return [line]
      const event = synthetic ? translateEvent(line, FILE_COMMAS, synthetic.cache) : line
      if (event === undefined) return []
      const [, start = '', end = ''] = event.split(',', 3)
      return [this.colorize(event, FILE_COMMAS, assTime(end) - assTime(start), meta)]
    }).join('\n')
  }

  shouldColor (meta: SubtitleTrack) {
    if (!this.set.subtitleFollowVoice) return false
    return this.synthetic.has(Number(meta.number)) || normalizeLanguage(meta.language, meta.name) !== this.audioLanguage
  }

  colorize (event: string, commas: number, duration: number, meta: SubtitleTrack) {
    if (!this.shouldColor(meta)) return event
    const [head, body] = splitEvent(event, commas)
    // leave positioned signs and drawings in their own colors
    if (!body || /\\(pos|move|p[1-9])/.test(body)) return event
    return head + colorTags(this.set.subtitleVoiceStartColor, this.set.subtitleVoiceEndColor, duration) + body
  }

  scheduleDetection () {
    clearTimeout(this._detectTimer)
    this._detectTimer = setTimeout(() => this.addSyntheticTracks(), 1500)
  }

  addSyntheticTracks () {
    if (this._destroyed) return
    const real = Object.entries(this._tracks.value)
      .map(([number, track]) => ({ number: Number(number), ...track }))
      .filter(({ number, meta }) => number < SYNTHETIC_TRACK && meta.type)
    const source = real.find(({ meta }) => !meta.forced && normalizeLanguage(meta.language, meta.name) === 'eng') ?? real.find(({ meta }) => !meta.forced) ?? real[0]
    if (!source) return

    const missing = missingLanguages(this.set.subtitleExtraLanguages, real.map(({ meta }) => meta))
    Object.entries(EXTRA_LANGUAGES).forEach(([code, label], index) => {
      const language = code as ExtraLanguage
      const number = SYNTHETIC_TRACK + index
      if (!missing.includes(language)) {
        this.synthetic.delete(number)
        Reflect.deleteProperty(this._tracks.value, number)
        if (this.current.value === number) this.selectCaptions(source.number, false)
        return
      }
      if (this.synthetic.has(number)) return
      const key = cacheKey(this.selected.hash, this.selected.id, source.number, language)
      this.synthetic.set(number, { source: source.number, language, key, cache: readCache(key), rendered: new Set(), failed: false })
      this.track(number).meta = { type: 'ass', header: source.meta.header, number, name: `${label} (Auto)`, language, _compressed: false, default: false, forced: false }
    })

    if (!this._voiceSynced) {
      this._voiceSynced = true
      this.syncVoice()
    }
  }

  setAudioLanguage (language: string | undefined) {
    const next = normalizeLanguage(language ?? this.set.audioLanguage)
    const changed = next !== this.audioLanguage
    this.audioLanguage = next
    if (changed) this.syncVoice()
  }

  // show the subtitles matching the spoken language, when there are any
  syncVoice () {
    if (!this.set.subtitleFollowVoice || !this.set.subtitleLanguage) return
    const tracks = Object.entries(this._tracks.value).filter(([_, { meta }]) => !meta.forced)
    const wanted = this.audioLanguage === 'jpn' ? ['jpn', 'ja-ro'] : [this.audioLanguage]
    for (const language of wanted) {
      // object keys are in numeric order, so real tracks come before translated ones
      const match = tracks.find(([_, { meta }]) => normalizeLanguage(meta.language, meta.name) === language)
      if (match) return this.selectCaptions(match[0], false)
    }
    if (this.current.value !== -1) return this.selectCaptions(this.current.value, false)
  }

  scheduleTranslation () {
    this._translateTimer ??= setTimeout(() => {
      this._translateTimer = undefined
      this.translateTrack(Number(this.current.value))
    }, 1000)
  }

  // requests run one after another. failures warn once and never affect playback
  translateTrack (number: number) {
    this._queue = this._queue.then(async () => {
      const synthetic = this.synthetic.get(number)
      if (!synthetic || synthetic.failed || this._destroyed || this.current.value === -1 || Number(this.current.value) !== number) return
      const source = this._tracks.value[synthetic.source]
      if (!source) return

      const cues = [
        ...(source.meta.header ?? '').split('\n').filter(l => l.startsWith('Dialogue:')).map(l => ({ time: assTime(l.split(',', 2)[1] ?? ''), body: splitEvent(l, FILE_COMMAS)[1] })),
        ...[...source.events.values()].map(e => ({ time: e.time, body: splitEvent(e.text, CHUNK_COMMAS)[1] }))
      ]
      const lines = fromPlayhead(cues, (this.video?.currentTime ?? 0) * 1000).flatMap(({ body }) => {
        const { lines, drawing } = stripTags(body)
        return drawing ? [] : lines.filter(l => l)
      })
      if (lines.every(l => synthetic.cache.has(l))) return await this.renderTranslated(number)

      try {
        await fillCache(synthetic.cache, lines, normalizeLanguage(source.meta.language, source.meta.name), synthetic.language, {
          // saved as it goes, so an interrupted track resumes where it stopped
          // and shown as it goes, without waiting for the whole episode
          onChunk: () => {
            writeCache(synthetic.key, synthetic.cache)
            this.renderTranslated(number).catch(console.error)
          },
          stopped: () => this._destroyed || Number(this.current.value) !== number
        })
      } catch (error) {
        console.error(error)
        synthetic.failed = true
        if (!this._warned) toast.warning('Subtitle Translation Failed', { description: 'Playback continues with the original subtitles available.' })
        this._warned = true
        return
      }
      if (this._destroyed || Number(this.current.value) !== number) return
      // file cues are part of the header, so it has to be set again
      if (source.meta.header?.includes('\nDialogue:')) await this.selectCaptions(number, false)
      else await this.renderTranslated(number)
    }).catch(console.error)
  }

  async renderTranslated (number: number) {
    const synthetic = this.synthetic.get(number)
    const track = this._tracks.value[number]
    const source = synthetic && this._tracks.value[synthetic.source]
    if (!source || !track || !this.jassub) return
    for (const [key, { text, time, duration }] of source.events) {
      if (synthetic.rendered.has(key)) continue
      const event = translateEvent(text, CHUNK_COMMAS, synthetic.cache)
      if (event === undefined) continue
      synthetic.rendered.add(key)
      await this.jassub.renderer.processChunk(this.colorize(event, CHUNK_COMMAS, duration, track.meta), time, duration)
    }
  }

  destroy () {
    this._destroyed = true
    this._unsubscribe?.()
    clearTimeout(this._retryTimer)
    clearTimeout(this._detectTimer)
    clearTimeout(this._translateTimer)
    this.jassub?.destroy()
    for (const { events } of Object.values(this._tracks.value)) {
      events.clear()
    }
  }

  static convertSubText (text: string, type: string) {
    const srtRx = /(?:\d+\r?\n)?(\S{9,12})\s?-->\s?(\S{9,12})(.*)\r?\n([\s\S]*)$/i
    const srt = (text: string) => {
      const subtitles = []
      const replaced = text.replace(/\r/g, '')
      for (const split of replaced.split(/\r?\n\r?\n/)) {
        const match: string[] | null = split.match(srtRx)
        if (match?.length !== 5) continue
        // timestamps
        match[1] = match[1]!.match(/.*[.,]\d{2}/)![0]
        match[2] = match[2]!.match(/.*[.,]\d{2}/)![0]
        if (match[1].length === 9) {
          match[1] = '0:' + match[1]
        } else {
          if (match[1][0] === '0') {
            match[1] = match[1].substring(1)
          }
        }
        match[1].replace(',', '.')
        if (match[2].length === 9) {
          match[2] = '0:' + match[2]
        } else {
          if (match[2][0] === '0') {
            match[2] = match[2].substring(1)
          }
        }
        match[2].replace(',', '.')
        // create array of all tags
        const matches = match[4]?.match(/<[^>]+>/g)
        if (matches) {
          matches.forEach(matched => {
            if (matched.includes('</')) { // check if its a closing tag
              match[4] = match[4]!.replace(matched, matched.replace('</', '{\\').replace('>', '0}'))
            } else {
              match[4] = match[4]!.replace(matched, matched.replace('<', '{\\').replace('>', '1}'))
            }
          })
        }
        subtitles.push('Dialogue: 0,' + match[1].replace(',', '.') + ',' + match[2].replace(',', '.') + ',Default,,0,0,0,,' + match[4]!.replace(/\r?\n/g, '\\N'))
      }
      return subtitles
    }
    const subRx = /[{[](\d+)[}\]][{[](\d+)[}\]](.+)/i
    const sub = (text: string) => {
      const subtitles = []
      const replaced = text.replace(/\r/g, '')
      let frames = 1000 / Number(replaced.match(subRx)?.[3])
      if (!frames || isNaN(frames)) frames = 41.708
      for (const split of replaced.split('\r?\n')) {
        const match = split.match(subRx)
        if (match) subtitles.push('Dialogue: 0,' + toTS((Number(match[1]) * frames) / 1000, 1) + ',' + toTS((Number(match[2]) * frames) / 1000, 1) + ',Default,,0,0,0,,' + match[3]?.replace('|', '\\N'))
      }
      return subtitles
    }
    if (type === 'ass') {
      return { type: 'ass', header: text }
    } else if (type === 'srt' || type === 'vtt') {
      return { type: 'srt', header: defaultHeader + srt(text).join('\n') }
    } else if (type === 'sub') {
      return { type: 'sub', header: defaultHeader + sub(text).join('\n') }
    } else {
      // subbers have a tendency to not set the extensions at all
      if (text.startsWith('[Script Info]')) return { type: 'ass', header: text }
      if (srtRx.test(text)) return { type: 'srt', header: defaultHeader + srt(text).join('\n') }
      if (subRx.test(text)) return { type: 'sub', header: defaultHeader + sub(text).join('\n') }
    }
  }
}
