<script lang='ts' context='module'>
  // the torrent and video stages use separate loaders, so remember the fill between them
  let fill = { id: 0, start: 0, left: 0 }
</script>

<script lang='ts'>
  // Stremio-style loader: the title logo fills with colour over the player until there is video to show.
  import { onDestroy } from 'svelte'

  import WaterLogo from './waterLogo.svelte'

  import type { Media } from '#lib/modules/anilist'

  import { title } from '#lib/modules/anilist'
  import { episodes } from '#lib/modules/anizip'
  import { settings } from '#lib/modules/settings'
  import { animeWordmarkPng } from '#lib/modules/wordmark'

  export let media: Media

  if (fill.id !== media.id || (fill.left && Date.now() - fill.left > 1500)) fill = { id: media.id, start: Date.now(), left: 0 }
  fill.left = 0
  const elapsed = Date.now() - fill.start
  onDestroy(() => { fill.left = Date.now() })

  // the official title logo, when there is one. until it has loaded, the generated wordmark stands in
  let clearlogo: { id: number, url: string } | undefined
  $: name = title(media)
  $: logo = clearlogo?.id === media.id ? clearlogo.url : animeWordmarkPng(name, media.coverImage?.color ?? '#38bdf8')

  $: loadLogo(media.id)

  const layouts = { below: 'flex-col', above: 'flex-col-reverse', right: 'flex-row', left: 'flex-row-reverse' }

  async function loadLogo (id: number) {
    try {
      const url = (await episodes(id))?.images?.find(image => image.coverType === 'Clearlogo')?.url
      if (!url) return
      const image = new Image()
      image.onload = () => { clearlogo = { id, url } }
      image.src = url
    } catch {
      // keep the wordmark
    }
  }
</script>

<div class='pointer-events-none absolute inset-0 grid place-items-center bg-black' role='status' aria-label='Loading {name}'>
  <div class='flex w-full max-w-lg items-center justify-center gap-4 px-4 {layouts[$settings.playerLoadingSpinnerPosition] ?? layouts.below}'>
    <div class='grid w-full min-w-0 max-w-md place-items-center'>
      {#if logo}
        <WaterLogo src={logo} alt={name} {elapsed} class='max-h-[40vh] w-full px-[10%]' />
      {:else}
        <div class='text-center text-3xl font-black text-white'>{name}</div>
      {/if}
    </div>
    <div class='spinner size-9 shrink-0 rounded-full border-[3px] border-white/20 border-t-primary' aria-hidden='true' />
  </div>
</div>

<style>
  .spinner {
    animation: spin 0.8s linear infinite;
  }

  @keyframes spin {
    to { rotate: 360deg; }
  }

  /* a still, fully coloured ring instead of motion */
  @media (prefers-reduced-motion: reduce) {
    .spinner {
      animation: none;
      border-color: var(--primary);
    }
  }

  :global(.legacy-ui) .spinner {
    animation: none;
    border-color: var(--primary);
  }
</style>
