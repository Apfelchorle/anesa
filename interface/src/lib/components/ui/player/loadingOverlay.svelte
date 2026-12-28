<script lang='ts'>
  import CircleX from '@lucide/svelte/icons/circle-x'
  import { onDestroy, onMount } from 'svelte'
  import { get } from 'svelte/store'

  import type { Media } from '#lib/modules/anilist'

  import { page } from '#lib/app-state'
  import { cover, title } from '#lib/modules/anilist'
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
  class='loading-overlay-enter fixed inset-0 z-[120] flex items-center justify-center overflow-hidden bg-black/55 p-4 backdrop-blur-md'
  role='dialog'
  aria-modal='true'
  aria-label='Loading {mediaTitle}'
  tabindex='-1'
  use:focusTrap
  style='--origin-x: {x}px; --origin-y: {y}px'>
  {#if cover(media)}
    <img src={cover(media)} alt='' aria-hidden='true' class='pointer-events-none absolute inset-0 size-full scale-110 object-cover opacity-15 blur-2xl' />
  {/if}
  <div class='relative flex w-full max-w-[min(92vw,36rem)] flex-col items-center gap-5 rounded-2xl border border-border/60 bg-background/85 p-6 shadow-2xl'>
    {#if wordmark}
      <img src={wordmark} alt={mediaTitle} class='w-full max-w-[28rem] select-none drop-shadow-[0_8px_24px_rgba(0,0,0,0.65)]' />
    {:else}
      <div class='text-center text-3xl font-black tracking-tight text-foreground'>{mediaTitle}</div>
    {/if}
    <div class='w-full max-w-[24rem] space-y-2'>
      <div class='flex items-center justify-between text-[11px] font-semibold uppercase tracking-widest text-muted-foreground'>
        <span class='loading-shimmer'>Preparing stream</span>
        <span>{Math.round(progress * 100)}%</span>
      </div>
      <div
        class='h-2 w-full overflow-hidden rounded-full bg-muted'
        role='progressbar'
        aria-label='Loading torrent metadata'
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.round(progress * 100)}>
        <div
          class='h-full rounded-full bg-gradient-to-r from-primary/70 via-primary to-primary/80 shadow-[0_0_18px_rgba(255,255,255,0.35)] transition-[width] duration-200 ease-out'
          style='width: {Math.max(4, progress * 100)}%' />
      </div>
      <div class='text-center text-xs text-muted-foreground'>Loading torrent metadata, this might take a minute...</div>
    </div>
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

    .loading-shimmer {
      background: linear-gradient(90deg, currentColor 0%, #fff 50%, currentColor 100%);
      background-size: 200% 100%;
      background-clip: text;
      -webkit-background-clip: text;
      color: transparent;
      animation: loading-shimmer 2.2s linear infinite;
    }

    @keyframes loading-shimmer {
      from {
        background-position: 200% 0;
      }

      to {
        background-position: -200% 0;
      }
    }
  }
</style>
