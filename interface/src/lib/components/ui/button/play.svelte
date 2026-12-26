<script lang='ts'>
  import Play from '@lucide/svelte/icons/play'

  import { playEp } from '../player/mediahandler.svelte'

  import type { Media } from '#lib/modules/anilist'

  import { Button, iconSizes, type Props } from '#lib/components/ui/button'
  import { list, progress } from '#lib/modules/auth'
  import { clickwrap, keywrap } from '#lib/modules/navigate'
  import { cn } from '#lib/utils'

  type $$Props = Props & { media: Media }

  let className: $$Props['class'] = ''
  export { className as class }
  export let media: Media
  export let size: NonNullable<$$Props['size']> = 'xs'

  $: status = list(media)
  $: progressStore = progress(media)

  function play () {
    const episode = $status === 'COMPLETED' ? 1 : ($progressStore ?? 0) + 1
    $playEp(media, episode)
  }
</script>

<Button class={cn(className, 'group font-bold flex items-center justify-center')} {size} on:click={clickwrap(play)} on:keydown={keywrap(play)}>
  <Play fill='currentColor' class='mr-2 transition-[translate,scale] duration-200 ease-out motion-safe:group-hover:translate-x-0.5 motion-safe:group-hover:scale-110 motion-safe:group-active:translate-x-0 motion-safe:group-active:scale-90' size={iconSizes[size]} />
  {#if $status === 'COMPLETED'}
    Rewatch
  {:else if $status === 'CURRENT' || $status === 'REPEATING' || $status === 'PAUSED'}
    Continue
  {:else}
    Watch Now
  {/if}
</Button>
