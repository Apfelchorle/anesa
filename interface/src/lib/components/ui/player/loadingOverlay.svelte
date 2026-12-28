<script lang='ts'>
  import CircleX from '@lucide/svelte/icons/circle-x'
  import { onDestroy, onMount } from 'svelte'
  import { get } from 'svelte/store'

  import type { Media } from '#lib/modules/anilist'

  import { page } from '#lib/app-state'
  import { cover, title } from '#lib/modules/anilist'
  import { episodes } from '#lib/modules/anizip'
  import native from '#lib/modules/native'
  import { server } from '#lib/modules/torrent'
  import { animeWordmarkPng } from '#lib/modules/wordmark'

  export let media: Media
  export let x: number
  export let y: number
  export let hash: string | undefined = undefined
  export let startedAt: number | undefined = undefined

  const stats = server.stats

  let elapsed = Math.max(0, startedAt ? Date.now() - startedAt : 0)
  let polledProgress = 0
  let timer: ReturnType<typeof setInterval> | undefined
  let statsTimer: ReturnType<typeof setInterval> | undefined
  let cancelButton: HTMLButtonElement | undefined

  $: mediaTitle = title(media)
  $: accent = media.coverImage?.color || '#ffffff'
  $: wordmark = animeWordmarkPng(mediaTitle, accent)

  // Fill slowly toward ~90% based on elapsed time, and prefer real torrent
  // progress only when it belongs to the torrent we are loading. Never snap
  // to 100% before metadata has actually resolved.
  $: statsProgress = hash && $stats.hash === hash ? ($stats.progress || 0) : 0
  $: realProgress = Math.max(polledProgress, statsProgress)
  $: eased = 0.92 * (1 - Math.exp(-elapsed / 4000))
  $: progress = Math.min(0.97, Math.max(realProgress, eased))

  // the official title logo, when there is one. until it has loaded, the generated wordmark stands in
  let clearlogo: string | undefined
  $: logo = clearlogo ?? wordmark

  async function loadLogo () {
    try {
      const url = (await episodes(media.id))?.images?.find(image => image.coverType === 'Clearlogo')?.url
      if (!url) return
      const image = new Image()
      image.onload = () => { clearlogo = url }
      image.src = url
    } catch {
      // keep the wordmark
    }
  }

  async function pollStats () {
    if (!hash) return
    try {
      const info = await native.torrentInfo(hash)
      if (info?.hash === hash && Number.isFinite(info.progress)) {
        polledProgress = Math.max(0, Math.min(1, info.progress))
      }
    } catch {
      // The torrent may not be registered yet; the next poll will retry.
    }
  }

  onMount(() => {
    cancelButton?.focus()
    loadLogo()
    timer = setInterval(() => {
      elapsed += 100
    }, 100)
    if (hash) {
      pollStats()
      statsTimer = setInterval(pollStats, 500)
    }
  })

  onDestroy(() => {
    if (timer) clearInterval(timer)
    if (statsTimer) clearInterval(statsTimer)
  })

  function cancel () {
    const returnFromPlayer = get(page).route.id === '/app/player' && window.history.length > 1
    server.close()
    if (returnFromPlayer) history.back()
  }

  function handleKeydown (event: KeyboardEvent) {
    if (event.key !== 'Escape') return
    event.preventDefault()
    event.stopPropagation()
    cancel()
  }

  /** Keep keyboard focus on Cancel even when navigation resets it to body. */
  function focusTrap (node: HTMLElement) {
    const focusCancel = () => {
      if (cancelButton?.isConnected) cancelButton.focus({ preventScroll: true })
      else node.focus({ preventScroll: true })
    }
    const frame = requestAnimationFrame(focusCancel)

    function handleFocusIn (event: FocusEvent) {
      if (event.target instanceof Node && !node.contains(event.target)) focusCancel()
    }

    function handleTab (event: KeyboardEvent) {
      if (event.key !== 'Tab') return
      event.preventDefault()
      focusCancel()
    }

    document.addEventListener('focusin', handleFocusIn)
    node.addEventListener('keydown', handleTab)
    return {
      destroy () {
        cancelAnimationFrame(frame)
        document.removeEventListener('focusin', handleFocusIn)
        node.removeEventListener('keydown', handleTab)
      }
    }
  }
</script>

<svelte:window on:keydown={handleKeydown} />

<div
  class='loading-overlay-enter fixed inset-0 z-[120] flex items-center justify-center overflow-hidden bg-black/80 p-4 backdrop-blur-md'
  role='dialog'
  aria-modal='true'
  aria-label='Loading {mediaTitle}'
  tabindex='-1'
  use:focusTrap
  style='--origin-x: {x}px; --origin-y: {y}px'>
  {#if cover(media)}
    <img src={cover(media)} alt='' aria-hidden='true' class='pointer-events-none absolute inset-0 size-full scale-110 object-cover opacity-15 blur-2xl' />
  {/if}
  <div class='relative flex w-full max-w-[28rem] flex-col items-center gap-6'>
    <!-- a faint copy of the logo, with a bright copy on top that fills from left to right -->
    <div
      class='logo-pulse grid w-full place-items-center'
      role='progressbar'
      aria-label='Loading {mediaTitle}'
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={Math.round(progress * 100)}>
      {#if logo}
        <img src={logo} alt='' class='col-start-1 row-start-1 max-h-60 max-w-full select-none opacity-20' />
        <img src={logo} alt={mediaTitle} class='col-start-1 row-start-1 max-h-60 max-w-full select-none transition-[clip-path] duration-200 ease-out' style='clip-path: inset(0 {100 - progress * 100}% 0 0)' />
      {:else}
        <div class='text-center text-3xl font-black tracking-tight text-foreground'>{mediaTitle}</div>
      {/if}
    </div>
    <div class='text-center text-xs text-muted-foreground'>{Math.round(progress * 100)}% · Loading torrent metadata</div>
    <button
      bind:this={cancelButton}
      type='button'
      class='press-feedback inline-flex h-9 items-center gap-1.5 rounded-full border border-border/70 bg-background/70 px-3 text-xs font-medium text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring/60 focus-visible:ring-offset-2 focus-visible:ring-offset-background'
      on:click={cancel}>
      <CircleX size={14} aria-hidden='true' />
      Cancel
    </button>
  </div>
</div>

<style>
  @media (prefers-reduced-motion: no-preference) {
    .loading-overlay-enter {
      transform-origin: var(--origin-x, 50vw) var(--origin-y, 50vh);
      animation: loading-overlay-grow 420ms cubic-bezier(0.22, 1, 0.36, 1) both;
    }

    @keyframes loading-overlay-grow {
      from {
        opacity: 0;
        scale: 0.12;
        filter: blur(8px);
      }

      to {
        opacity: 1;
        scale: 1;
        filter: blur(0);
      }
    }

    .logo-pulse {
      animation: logo-pulse 2s ease-in-out infinite;
    }

    @keyframes logo-pulse {
      0%, 100% {
        opacity: 0.4;
        scale: 1;
      }

      50% {
        opacity: 1;
        scale: 1.05;
      }
    }
  }
</style>
