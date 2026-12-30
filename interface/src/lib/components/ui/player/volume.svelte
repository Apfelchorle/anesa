<script lang='ts'>
  import Volume from '@lucide/svelte/icons/volume'
  import Volume1 from '@lucide/svelte/icons/volume-1'
  import VolumeOff from '@lucide/svelte/icons/volume-off'
  import VolumeX from '@lucide/svelte/icons/volume-x'

  import Volume2 from '#lib/components/icons/Volume2.svelte'
  import { Button } from '#lib/components/ui/button'
  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import { keywrap } from '#lib/modules/navigate'
  import { settings } from '#lib/modules/settings'
  import { clamp, cn } from '#lib/utils'

  export let volume: number
  export let muted: boolean
  let seekbar: HTMLDivElement

  let seeking = false

  $: modern = $settings.tabDesigns.player === 'modern' && !$settings.legacyUI
  $: percent = muted ? 0 : Math.round(volume * 100)

  function calculatePositionProgress ({ pageX, currentTarget }: PointerEvent) {
    const target = currentTarget as HTMLDivElement
    const float = clamp((pageX - target.getBoundingClientRect().left) / target.clientWidth, 0, 1) * 2
    if (seeking) {
      volume = float
    }
  }

  function startSeeking (e: PointerEvent) {
    seeking = true
    calculatePositionProgress(e)

    if (e.pointerId) seekbar.setPointerCapture(e.pointerId)
  }
  function endSeeking ({ pointerId }: PointerEvent) {
    seeking = false
    if (pointerId) seekbar.releasePointerCapture(pointerId)
  }

  function mute () {
    muted = !muted
  }
</script>

<div class={cn(
  'hidden sm:flex flex-row items-center group/volume',
  modern ? 'relative isolate rounded-full h-11 pr-3 gap-1' : 'size-full gap-2'
)}>
  {#if modern}<GlassBackdrop />{/if}
  <Button class={cn('p-3', modern ? 'size-10' : 'w-12 h-12')} variant='ghost' aria-label={muted ? 'Unmute' : 'Mute'} on:click={mute} on:keydown={keywrap(mute)}>
    {#if muted}
      <VolumeOff size={modern ? '20px' : '24px'} fill='currentColor' />
    {:else if volume === 0}
      <VolumeX size={modern ? '20px' : '24px'} fill='currentColor' />
    {:else if volume < 0.2}
      <Volume size={modern ? '20px' : '24px'} fill='currentColor' />
    {:else if volume < 0.7}
      <Volume1 size={modern ? '20px' : '24px'} fill='currentColor' />
    {:else}
      <Volume2 size={modern ? '20px' : '24px'} fill='currentColor' />
    {/if}
  </Button>
  <div class={cn('flex items-center cursor-pointer', modern ? 'h-full w-20' : 'h-full w-24 overflow-clip')}
    bind:this={seekbar}
    on:pointerdown={startSeeking}
    on:pointerup={endSeeking}
    on:pointermove={calculatePositionProgress}
    on:pointercancel={endSeeking}>
    {#if modern}
      <div class='w-full h-1.5 rounded-full bg-white/20 relative overflow-visible'>
        <div class='h-full rounded-full bg-primary transition-[width] duration-75' style:width='{clamp(muted ? 0 : volume * 50, 0, 100)}%' />
        <div
          class='pointer-events-none absolute top-1/2 -translate-y-1/2 -translate-x-1/2 size-3 rounded-full bg-white shadow-[0_1px_6px_rgba(0,0,0,0.5)] transition-transform duration-100 group-hover/volume:scale-110'
          style:left='{clamp(muted ? 0 : volume * 50, 0, 100)}%' />
      </div>
    {:else}
      <div class='w-full h-0.5 overflow-clip rounded-[2px] relative transform-gpu transition-transform -translate-x-full group-select/volume:translate-x-0'>
        <div class='w-full bg-[rgba(217,217,217,0.4)] h-full' />
        <div class='w-full bg-primary h-full absolute top-0 left-0 transform-gpu' style:transform='translate3d({volume * 50 - 100}%, 0, 0)' />
      </div>
    {/if}
  </div>
  {#if modern}
    <span class={cn('text-[11px] font-semibold tabular-nums min-w-[2.4rem] text-right', percent > 100 ? 'text-primary' : 'text-foreground/75')}>{percent}%</span>
  {/if}
</div>
