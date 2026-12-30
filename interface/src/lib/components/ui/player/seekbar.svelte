<script context='module' lang='ts'>
  type percent = number

  interface BarSegment {
    size: percent
    text: string
    offset: percent
    scale: percent
  }

  interface Chapter {
    start: number
    end: number
    text: string
  }

  function clamp (value: percent): percent {
    return Math.min(Math.max(value, 0), 100)
  }

  function skewclamp (value: percent) {
    const clamp = Math.min(Math.max(value, 0), 100)

    return clamp === 0 ? -5 : clamp
  }

</script>

<script lang='ts'>
  import { createEventDispatcher } from 'svelte'

  import { getChapterTitle } from './chapters'

  import type Thumbnailer from './thumbnailer'

  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import { customDoubleClick } from '#lib/modules/navigate'
  import { settings } from '#lib/modules/settings'
  import SUPPORTS from '#lib/modules/settings/supports'
  import { cn, toTS } from '#lib/utils'

  $: modern = $settings.tabDesigns.player === 'modern' && !$settings.legacyUI

  const dispatch = createEventDispatcher<{
    seeking: null
    seeked: null
    dblclick: MouseEvent
  }>()
  // state
  export let chapters: Chapter[] = []
  export let currentTime = 0
  export let duration: number
  export let buffer = 0

  $: progress = duration > 0 && Number.isFinite(duration) ? clamp(currentTime / duration * 100) : 0
  export let seek = 0
  let initialSeekPercent = 0

  $: segments = makeSegments(chapters, duration)

  function makeSegments (chapters: Chapter[], length: number): BarSegment[] {
    const barSegments: BarSegment[] = []
    let offset = 0

    for (const chapter of chapters) {
      const chapterDuration = chapter.end - chapter.start
      if (chapterDuration > 0) { // Still necessary to handle empty "missing" segments.
        const size = (chapterDuration / length) * 100
        barSegments.push({
          size,
          text: chapter.text,
          offset,
          scale: 100 / size
        })
        offset += size
      }
    }

    if (!barSegments.length) barSegments.push({ size: 100, text: '', offset: 0, scale: 1 })

    return barSegments
  }
  // seeking

  let seekbar: HTMLDivElement

  export let seeking = false

  function percentPosition ({ pageX, currentTarget }: PointerEvent) {
    const target = currentTarget as HTMLDivElement
    return clamp((pageX - target.getBoundingClientRect().left) / target.clientWidth * 100)
  }

  function calculatePositionProgress (e: PointerEvent) {
    const target = clamp(percentPosition(e) - initialSeekPercent)
    if (seeking) {
      progress = target
    }
    seek = target
  }

  function endHover () {
    seek = 0
  }

  function startSeeking (e: PointerEvent) {
    seeking = true
    initialSeekPercent = e.pointerType === 'touch' ? percentPosition(e) - progress : 0
    calculatePositionProgress(e)

    if (e.pointerId) seekbar.setPointerCapture(e.pointerId)
    dispatch('seeking')
  }
  function endSeeking ({ pointerId }: PointerEvent) {
    seeking = false
    initialSeekPercent = 0
    if (pointerId && seekbar.hasPointerCapture(pointerId)) seekbar.releasePointerCapture(pointerId)
    dispatch('seeked')
  }

  function cancelSeeking (e: PointerEvent) {
    endSeeking(e)
    endHover()
  }

  // function checkThumbActive (progress: number, seek: number) {
  //   for (const { offset, size } of segments) {
  //     if (offset + size > progress) return offset + size > seek && offset < seek
  //   }
  //   return false
  // }

  $: seekTime = seek * duration / 100

  $: title = getChapterTitle(seekTime, chapters)

  export let thumbnailer: Thumbnailer

  $: seekIndex = Math.max(0, Math.floor(seekTime / thumbnailer.interval))

  let lastThumbnail: string | undefined

  async function getThumbnail (index: number) {
    const src = await thumbnailer.getThumbnail(index)
    if (src) lastThumbnail = src
    return src
  }
</script>

<div class='w-full flex cursor-pointer relative group/seekbar touch-none !transform-none' class:!cursor-grab={seeking}
  tabindex='0' role='slider' aria-valuenow='0'
  on:keydown
  use:customDoubleClick={{ condition: SUPPORTS.isAndroidTV, double: e => dispatch('dblclick', e), delay: 500 }}
  bind:this={seekbar}
  on:pointerdown={startSeeking}
  on:pointerup={endSeeking}
  on:pointermove={calculatePositionProgress}
  on:pointerleave={endHover}
  on:pointercancel={cancelSeeking}>
  {#each segments as chapter, i (chapter)}
    {@const { size, scale, offset } = chapter}
    {@const active = seek && seek > offset && seek < offset + size}
    <div class='w-full py-3.5 shrink-0 flex items-center justify-center' style:width='{size}%'>
      <div class={cn(
        'relative w-full flex items-center justify-center overflow-clip',
        modern ? 'h-1.5 rounded-full transition-[height] duration-150 group-hover/seekbar:h-2' : 'h-1 rounded-[2px]'
      )} class:ml-1={modern && !!i} class:ml-0.5={!modern && !!i}>
        <div class={cn(
          'absolute left-0 w-full transition-[height] duration-100',
          modern ? 'h-full bg-white/20 rounded-full' : 'h-0.5 bg-[rgba(217,217,217,0.4)]'
        )} class:h-1={!modern && active} />
        <div class={cn(
          'absolute left-0 w-full transition-[height] duration-100 transform-gpu',
          modern ? 'h-full bg-white/30 rounded-full' : 'h-0.5 bg-[rgba(217,217,217,0.4)]'
        )} class:h-1={!modern && active} style:transform='translate3d({skewclamp(scale * (buffer - offset)) - 100}%, 0, 0)' />
        <div class={cn(
          'absolute left-0 w-full transition-[height] duration-100 transform-gpu',
          modern ? 'h-full bg-white/45 rounded-full' : 'h-0.5 bg-[rgba(217,217,217,0.4)]'
        )} class:h-1={!modern && active} style:transform='translate3d({skewclamp(scale * (seek - offset)) - 100}%, 0, 0)' />
        <div class={cn(
          'absolute w-full left-0 transition-[height] duration-100 transform-gpu',
          modern ? 'h-full bg-primary rounded-full shadow-[0_0_12px_var(--primary)]' : 'h-0.5 bg-primary'
        )} class:h-1={!modern && active} style:transform='translate3d({skewclamp(scale * (progress - offset)) - 100}%, 0, 0)' />
      </div>
    </div>
  {/each}
  {#if modern}
    <div
      class='pointer-events-none absolute top-1/2 -translate-y-1/2 -translate-x-1/2 size-3.5 rounded-full bg-white shadow-[0_2px_10px_rgba(0,0,0,0.55),0_0_0_2px_rgba(255,255,255,0.25)] transition-[scale,opacity] duration-150 opacity-0 group-hover/seekbar:opacity-100 scale-75 group-hover/seekbar:scale-100'
      class:!opacity-100={seeking}
      class:!scale-110={seeking}
      style:left='{clamp(seeking ? seek : progress)}%' />
  {/if}
  {#if !seeking && seek}
    <div class='absolute w-full transform-gpu flex pointer-events-none group-hover/seekbar:opacity-100 opacity-0 bottom-10' style:transform='translate3d(clamp(76px, {clamp(seek)}%, calc(100% - 76px)), 0, 0)'>
      <div class={cn(
        '-translate-x-1/2 text-xs leading-none text-nowrap flex flex-col justify-center items-center gap-1 overflow-hidden shadow-2xl',
        modern
          ? 'relative isolate rounded-2xl py-2 px-3 has-[img]:p-1 text-foreground'
          : 'rounded-lg bg-foreground border-primary border py-2 px-3 has-[img]:p-0 text-background text-sm'
      )}>
        {#if modern}<GlassBackdrop className='bg-popover/60' />{/if}
        {#await getThumbnail(seekIndex)}
          {#if lastThumbnail}
            <div class={cn('relative overflow-hidden', modern ? 'rounded-xl' : 'rounded-lg')}>
              <img src={lastThumbnail} alt='thumbnail' class={cn('w-40 min-h-10 brightness-[0.6]', modern ? 'rounded-xl' : 'rounded-lg')} loading='lazy' decoding='async' />
              <div class='absolute inset-0 bg-gradient-to-r from-transparent via-white/10 to-transparent animate-[shine_1.6s_ease-in-out_infinite]' />
            </div>
            {#if title}
              <div class={cn('max-w-28 text-ellipsis overflow-clip absolute top-1.5 px-2 py-0.5 text-[11px] font-medium', modern ? 'isolate rounded-full text-foreground' : 'top-0 bg-primary py-1 rounded-b-lg')}>
                {#if modern}<GlassBackdrop />{/if}
                {title}
              </div>
            {/if}
            <div class={cn('absolute bottom-1.5 px-2 py-0.5 text-[11px] font-semibold tabular-nums', modern ? 'isolate rounded-full text-foreground' : 'bottom-0 bg-primary py-1 rounded-t-lg')}>
              {#if modern}<GlassBackdrop />{/if}
              {toTS(seekTime)}
            </div>
          {:else}
            {#if title}
              <div class='max-w-28 text-ellipsis overflow-clip opacity-75'>{title}</div>
            {/if}
            <div class='font-semibold tabular-nums'>{toTS(seekTime)}</div>
          {/if}
        {:then src}
          {#if src}
            <img {src} alt='thumbnail' class={cn('w-40 min-h-10', modern ? 'rounded-xl' : 'rounded-lg')} loading='lazy' decoding='async' />
            {#if title}
              <div class={cn('max-w-28 text-ellipsis overflow-clip absolute top-1.5 px-2 py-0.5 text-[11px] font-medium', modern ? 'isolate rounded-full text-foreground' : 'top-0 bg-primary py-1 rounded-b-lg')}>
                {#if modern}<GlassBackdrop />{/if}
                {title}
              </div>
            {/if}
            <div class={cn('absolute bottom-1.5 px-2 py-0.5 text-[11px] font-semibold tabular-nums', modern ? 'isolate rounded-full text-foreground' : 'bottom-0 bg-primary py-1 rounded-t-lg')}>
              {#if modern}<GlassBackdrop />{/if}
              {toTS(seekTime)}
            </div>
          {:else}
            {#if title}
              <div class='max-w-28 text-ellipsis overflow-clip opacity-75'>{title}</div>
            {/if}
            <div class='font-semibold tabular-nums'>{toTS(seekTime)}</div>
          {/if}
        {/await}
      </div>
    </div>
  {/if}
  <!-- <div class='absolute w-full transform-gpu flex pointer-events-none top-[18px]' style:--tw-translate-x='{clamp(seeking ? seek : progress)}%'>
    <div class='transform-gpu -translate-x-1/2 -translate-y-1/2 rounded-[50%] w-3 h-3 bg-white scale-0 transition-transform group-hover/seekbar:scale-{checkThumbActive(progress, seek) ? 100 : 75}' />
  </div> -->
</div>
