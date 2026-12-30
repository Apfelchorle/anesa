<script lang='ts'>
  import { createElement } from 'react'

  import ModernMenu from './ModernMenu'

  import type { DisplayItem, SubtitleItem, TrackItem } from './ModernMenu'
  import type { Chapter } from './chapters'
  import type { HTMLAttributes } from 'svelte/elements'

  import { react } from '#lib/liquid-glass/bridge'
  import { cn } from '#lib/utils'

  export let className: HTMLAttributes<HTMLDivElement>['class'] = ''
  export let id = ''
  export let open = false
  export let requestPath: string[] | null = null
  export let requestKey = 0

  export let audioTracks: Record<string, TrackItem[]>
  export let videoTracks: Record<string, TrackItem[]>
  export let onSelectAudio: (id: string) => void
  export let onSelectVideo: (id: string) => void
  export let subtitleGroups: Record<string, SubtitleItem[]>
  export let hasSubtitles: boolean
  export let currentSubtitle: number | string
  export let onSelectSubtitle: (number: number | string) => void
  export let onAddSubtitle: () => void
  export let subtitleDelay: number
  export let onSubtitleDelayChange: (delay: number) => void
  export let chapters: Chapter[]
  export let onSeekTo: (time: number) => void
  export let playbackRate: number
  export let onPlaybackRateChange: (rate: number) => void
  export let videoFiles: Array<{ name: string }>
  export let onSelectFile: (index: number) => void
  export let displays: DisplayItem[]
  export let onCast: (index: number) => void
  export let onScreenshot: () => void
  export let onFullscreen: () => void
  export let fullscreen: boolean
  export let pipActive: boolean
  export let onPip: () => void
  export let upscales: Record<string, string>
  export let upscale: string
  export let onUpscaleChange: (value: string) => void
  export let deband: boolean
  export let debandDisabled: boolean
  export let onDebandChange: () => void
  export let onKeybinds: () => void

  $: element = createElement(ModernMenu, {
    open,
    onOpenChange: (next: boolean) => { open = next },
    requestPath,
    requestKey,
    audioTracks,
    videoTracks,
    onSelectAudio,
    onSelectVideo,
    subtitleGroups,
    hasSubtitles,
    currentSubtitle,
    onSelectSubtitle,
    onAddSubtitle,
    subtitleDelay,
    onSubtitleDelayChange,
    chapters,
    onSeekTo,
    playbackRate,
    onPlaybackRateChange,
    videoFiles,
    onSelectFile,
    displays,
    onCast,
    onScreenshot,
    onFullscreen,
    fullscreen,
    pipActive,
    onPip,
    upscales,
    upscale,
    onUpscaleChange,
    deband,
    debandDisabled,
    onDebandChange,
    onKeybinds
  })
</script>

<div class={cn('inline-flex shrink-0', className, 'bg-transparent p-0 size-auto')} use:react={{ element, target: 'button', attrs: { id, 'aria-label': 'Player options' } }} />
