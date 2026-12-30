import { useEffect, useState } from 'react'

import {
  GlassMenu,
  GlassMenuCheckboxItem,
  GlassMenuContent,
  GlassMenuItem,
  GlassMenuRadioGroup,
  GlassMenuRadioItem,
  GlassMenuSeparator,
  GlassMenuShortcut,
  GlassMenuSub,
  GlassMenuSubContent,
  GlassMenuSubTrigger,
  GlassMenuTrigger
} from '#lib/liquid-glass/glass-menu'

export interface TrackItem {
  id: string
  label: string
  enabled?: boolean
}

export interface SubtitleItem {
  number: number | string
  name: string
}

export interface ChapterItem {
  text: string
  start: number
}

export interface DisplayItem {
  friendlyName: string
  host: string
}

export interface ModernMenuProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  requestPath: string[] | null
  requestKey: number
  audioTracks: Record<string, TrackItem[]>
  videoTracks: Record<string, TrackItem[]>
  onSelectAudio: (id: string) => void
  onSelectVideo: (id: string) => void
  subtitleGroups: Record<string, SubtitleItem[]>
  hasSubtitles: boolean
  currentSubtitle: number | string
  onSelectSubtitle: (number: number | string) => void
  onAddSubtitle: () => void
  subtitleDelay: number
  onSubtitleDelayChange: (delay: number) => void
  chapters: ChapterItem[]
  onSeekTo: (time: number) => void
  playbackRate: number
  onPlaybackRateChange: (rate: number) => void
  videoFiles: Array<{ name: string }>
  onSelectFile: (index: number) => void
  displays: DisplayItem[]
  onCast: (index: number) => void
  onScreenshot: () => void
  onFullscreen: () => void
  fullscreen: boolean
  pipActive: boolean
  onPip: () => void
  upscales: Record<string, string>
  upscale: string
  onUpscaleChange: (value: string) => void
  deband: boolean
  debandDisabled: boolean
  onDebandChange: () => void
  onKeybinds: () => void
}

const PLAYBACK_RATES = [0.5, 0.75, 1, 1.25, 1.5, 1.75, 2]

const formatTime = (time: number) => {
  const seconds = Math.max(0, Math.floor(time))
  const hours = Math.floor(seconds / 3600)
  const minutes = Math.floor((seconds % 3600) / 60)
  const rest = seconds % 60
  return `${hours ? `${hours}:` : ''}${hours ? String(minutes).padStart(2, '0') : minutes}:${String(rest).padStart(2, '0')}`
}

export default function ModernMenu (props: ModernMenuProps) {
  const {
    open,
    onOpenChange,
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
  } = props

  const [subOpen, setSubOpen] = useState<string | null>(null)
  const [delayText, setDelayText] = useState(String(subtitleDelay))

  useEffect(() => {
    if (!open) setSubOpen(null)
  }, [open])

  useEffect(() => {
    if (requestPath?.length) setSubOpen(requestPath[0] ?? null)
  }, [requestKey])

  useEffect(() => {
    setDelayText(String(subtitleDelay))
  }, [subtitleDelay])

  const selectedAudio = Object.values(audioTracks).flat().find(track => track.enabled)?.id ?? ''
  const selectedVideo = Object.values(videoTracks).flat().find(track => track.enabled)?.id ?? ''

  const subProps = (id: string) => ({
    open: subOpen === id,
    onOpenChange: (next: boolean) => setSubOpen(prev => next ? id : (prev === id ? null : prev))
  })

  const selectSubtitle = (value: string) => {
    const track = Object.values(subtitleGroups).flat().find(({ number }) => String(number) === value)
    onSelectSubtitle(track ? track.number : Number(value))
  }

  const updateDelay = (value: string) => {
    setDelayText(value)
    if (value.trim() !== '' && Number.isFinite(Number(value))) onSubtitleDelayChange(Number(value))
  }

  const commitDelay = () => {
    const value = Number(delayText)
    if (delayText.trim() !== '' && Number.isFinite(value)) onSubtitleDelayChange(value)
    else setDelayText(String(subtitleDelay))
  }

  return (
    <GlassMenu open={open} onOpenChange={onOpenChange}>
      <GlassMenuTrigger aria-label='Player options' className='w-12 px-0'>
        <svg viewBox='0 0 24 24' fill='currentColor' aria-hidden='true'>
          <circle cx='12' cy='5' r='1.7' />
          <circle cx='12' cy='12' r='1.7' />
          <circle cx='12' cy='19' r='1.7' />
        </svg>
      </GlassMenuTrigger>
      <GlassMenuContent side='top' align='end' className='min-w-60'>
        <div className='max-h-[min(72vh,34rem)] overflow-y-auto overscroll-contain pr-0.5'>
          {Object.keys(audioTracks).length > 0 && (
            <GlassMenuSub {...subProps('audio')}>
              <GlassMenuSubTrigger>Audio</GlassMenuSubTrigger>
              <GlassMenuSubContent>
                <div className='max-h-[min(55vh,22rem)] overflow-y-auto overscroll-contain'>
                  {Object.entries(audioTracks).map(([language, tracks]) => (
                    <GlassMenuSub key={language}>
                      <GlassMenuSubTrigger className='capitalize'>{language}</GlassMenuSubTrigger>
                      <GlassMenuSubContent>
                        <GlassMenuRadioGroup value={selectedAudio} onValueChange={value => onSelectAudio(value)}>
                          {tracks.map(track => (
                            <GlassMenuRadioItem key={track.id} value={track.id} closeOnSelect={true}>
                              {track.label}
                            </GlassMenuRadioItem>
                          ))}
                        </GlassMenuRadioGroup>
                      </GlassMenuSubContent>
                    </GlassMenuSub>
                  ))}
                </div>
              </GlassMenuSubContent>
            </GlassMenuSub>
          )}

          {Object.keys(videoTracks).length > 0 && (
            <GlassMenuSub {...subProps('video')}>
              <GlassMenuSubTrigger>Video</GlassMenuSubTrigger>
              <GlassMenuSubContent>
                <div className='max-h-[min(55vh,22rem)] overflow-y-auto overscroll-contain'>
                  {Object.entries(videoTracks).map(([language, tracks]) => (
                    <GlassMenuSub key={language}>
                      <GlassMenuSubTrigger className='capitalize'>{language}</GlassMenuSubTrigger>
                      <GlassMenuSubContent>
                        <GlassMenuRadioGroup value={selectedVideo} onValueChange={value => onSelectVideo(value)}>
                          {tracks.map(track => (
                            <GlassMenuRadioItem key={track.id} value={track.id} closeOnSelect={true}>
                              {track.label}
                            </GlassMenuRadioItem>
                          ))}
                        </GlassMenuRadioGroup>
                      </GlassMenuSubContent>
                    </GlassMenuSub>
                  ))}
                </div>
              </GlassMenuSubContent>
            </GlassMenuSub>
          )}

          {hasSubtitles && (
            <GlassMenuSub {...subProps('subs')}>
              <GlassMenuSubTrigger>Subtitles</GlassMenuSubTrigger>
              <GlassMenuSubContent>
                <div className='max-h-[min(55vh,22rem)] overflow-y-auto overscroll-contain'>
                  <GlassMenuRadioGroup value={String(currentSubtitle)} onValueChange={selectSubtitle}>
                    <GlassMenuRadioItem value='-1' closeOnSelect={true}>
                      OFF
                    </GlassMenuRadioItem>
                    {Object.entries(subtitleGroups).map(([language, tracks]) => (
                      <GlassMenuSub key={language}>
                        <GlassMenuSubTrigger className='capitalize'>{language}</GlassMenuSubTrigger>
                        <GlassMenuSubContent>
                          {tracks.map(({ number, name }, index) => (
                            <GlassMenuRadioItem key={`${number}-${index}`} value={String(number)} closeOnSelect={true}>
                              {name}
                            </GlassMenuRadioItem>
                          ))}
                        </GlassMenuSubContent>
                      </GlassMenuSub>
                    ))}
                  </GlassMenuRadioGroup>
                  <GlassMenuSeparator />
                  <GlassMenuItem onSelect={onAddSubtitle}>Add Subtitle File</GlassMenuItem>
                  <div className='relative flex h-10 items-center gap-2 rounded-2xl px-3.5'>
                    <span className='text-xs font-medium opacity-60'>Delay</span>
                    <input
                      type='number'
                      inputMode='numeric'
                      step='0.1'
                      value={delayText}
                      className='ml-auto h-8 w-20 rounded-xl border border-current/15 bg-current/5 px-2 text-right text-sm outline-none focus-visible:ring-2 focus-visible:ring-[#3291FF]'
                      onClick={event => event.stopPropagation()}
                      onPointerDown={event => event.stopPropagation()}
                      onKeyDown={event => event.stopPropagation()}
                      onChange={event => updateDelay(event.currentTarget.value)}
                      onBlur={commitDelay}
                      onKeyUp={event => { if (event.key === 'Enter') commitDelay() }}
                    />
                    <span className='text-xs font-medium opacity-60'>sec</span>
                  </div>
                </div>
              </GlassMenuSubContent>
            </GlassMenuSub>
          )}

          {chapters.length > 0 && (
            <GlassMenuSub {...subProps('chapters')}>
              <GlassMenuSubTrigger>Chapters</GlassMenuSubTrigger>
              <GlassMenuSubContent>
                <div className='max-h-[min(55vh,22rem)] overflow-y-auto overscroll-contain'>
                  {chapters.map(({ text, start }, index) => (
                    <GlassMenuItem key={index} onSelect={() => onSeekTo(start)}>
                      <span className='capitalize'>{text || '?'}</span>
                      <GlassMenuShortcut>{formatTime(start || 0)}</GlassMenuShortcut>
                    </GlassMenuItem>
                  ))}
                </div>
              </GlassMenuSubContent>
            </GlassMenuSub>
          )}

          <GlassMenuSub {...subProps('rate')}>
            <GlassMenuSubTrigger>Playback Rate</GlassMenuSubTrigger>
            <GlassMenuSubContent>
              <GlassMenuRadioGroup value={String(playbackRate)} onValueChange={value => onPlaybackRateChange(Number(value))}>
                {PLAYBACK_RATES.map(rate => (
                  <GlassMenuRadioItem key={rate} value={String(rate)} closeOnSelect={true}>
                    {rate}x
                  </GlassMenuRadioItem>
                ))}
              </GlassMenuRadioGroup>
            </GlassMenuSubContent>
          </GlassMenuSub>

          <GlassMenuSub {...subProps('playlist')}>
            <GlassMenuSubTrigger>Playlist</GlassMenuSubTrigger>
            <GlassMenuSubContent>
              <div className='max-h-[min(55vh,22rem)] max-w-xl overflow-y-auto overscroll-contain'>
                {videoFiles.map((file, index) => (
                  <GlassMenuItem key={index} title={file.name} onSelect={() => onSelectFile(index)}>
                    <span className='max-w-[18rem] truncate'>{file.name}</span>
                  </GlassMenuItem>
                ))}
              </div>
            </GlassMenuSubContent>
          </GlassMenuSub>

          {displays.length > 0 && (
            <GlassMenuSub {...subProps('cast')}>
              <GlassMenuSubTrigger>Cast</GlassMenuSubTrigger>
              <GlassMenuSubContent>
                {displays.map(({ friendlyName }, index) => (
                  <GlassMenuItem key={index} onSelect={() => onCast(index)}>
                    <span className='text-nowrap'>{friendlyName}</span>
                  </GlassMenuItem>
                ))}
              </GlassMenuSubContent>
            </GlassMenuSub>
          )}

          <GlassMenuSeparator />

          <GlassMenuItem onSelect={onScreenshot}>Screenshot</GlassMenuItem>
          <GlassMenuCheckboxItem value='fullscreen' checked={fullscreen} closeOnSelect={true} onCheckedChange={() => onFullscreen()}>
            Fullscreen
          </GlassMenuCheckboxItem>
          <GlassMenuCheckboxItem value='pip' checked={pipActive} closeOnSelect={true} onCheckedChange={() => onPip()}>
            Picture in Picture
          </GlassMenuCheckboxItem>

          <GlassMenuSeparator />

          <GlassMenuSub {...subProps('upscale')}>
            <GlassMenuSubTrigger>Anime4K Upscale</GlassMenuSubTrigger>
            <GlassMenuSubContent>
              <GlassMenuRadioGroup value={upscale} onValueChange={value => onUpscaleChange(value)}>
                {Object.entries(upscales).map(([value, label]) => (
                  <GlassMenuRadioItem key={value} value={value} closeOnSelect={true}>
                    {label}
                  </GlassMenuRadioItem>
                ))}
              </GlassMenuRadioGroup>
            </GlassMenuSubContent>
          </GlassMenuSub>

          <GlassMenuCheckboxItem value='deband' checked={deband} disabled={debandDisabled} closeOnSelect={true} onCheckedChange={() => onDebandChange()}>
            Deband
          </GlassMenuCheckboxItem>

          <GlassMenuSeparator />

          <GlassMenuItem onSelect={onKeybinds}>Keybinds</GlassMenuItem>
        </div>
      </GlassMenuContent>
    </GlassMenu>
  )
}
