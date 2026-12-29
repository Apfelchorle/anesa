<script lang='ts' context='module'>
  import { derived } from 'svelte/store'

  import { resolveFilesPoorly } from './resolver'

  import { server } from '#lib/modules/torrent'

  const active = derived(server.active, $active => resolveFilesPoorly($active))
</script>

<script lang='ts'>
  import { tick } from 'svelte'
  import { get } from 'svelte/store'
  import { persisted } from 'svelte-persisted-store'

  import LoadingOverlay from './loadingOverlay.svelte'
  import LogoLoader from './logoLoader.svelte'
  import Mediahandler from './mediahandler.svelte'
  import MiniplayerDropZone from './miniplayerDropZone.svelte'

  import { page } from '#lib/app-state'
  import { isPlaying } from '#lib/modules/idle'
  import { playerLoading, playerOrigin } from '#lib/modules/playerLoading'
  import { settings } from '#lib/modules/settings'
  import SUPPORTS from '#lib/modules/settings/supports'
  import { cn } from '#lib/utils'
  import { goto } from '$app/navigation'

  $: isMiniplayer = $page.route.id !== '/app/player'

  const hasActive = server.hasActive

  function closePlayer () {
    server.close()
  }

  function openPlayer () {
    if (!isMiniplayer) return
    if (!dragging) goto('/#/app/player')
  }

  let wrapper: HTMLDivElement

  /**
   * Position the player grow-out at the captured click point once Svelte has
   * applied the full-player layout (a torrent can resolve before navigation).
   */
  function playerEnter (node: HTMLElement, enabled: boolean) {
    let token = 0
    let destroyed = false

    async function update (enabled: boolean) {
      const current = ++token
      node.classList.remove('player-enter')
      node.style.transformOrigin = ''
      if (!enabled) return
      await tick()
      if (destroyed || current !== token) return
      const origin = get(playerOrigin)
      const rect = wrapper?.getBoundingClientRect()
      if (origin && rect) {
        node.style.transformOrigin = `${Math.round(origin.x - rect.left)}px ${Math.round(origin.y - rect.top)}px`
      }
      node.classList.add('player-enter')
    }

    update(enabled)
    return {
      update,
      destroy () {
        destroyed = true
        node.classList.remove('player-enter')
      }
    }
  }

  let dragging = false

  const bottom = persisted('player-bottom', '0px')
  const right = persisted('player-right', '100%')

  let firstX = 0
  let firstY = 0

  let dropTarget: HTMLDivElement | undefined
  let overDropTarget = false
  // where the miniplayer was docked before the drag, restored when it is dropped to close
  let dockedBottom = '0px'
  let dockedRight = '100%'

  const DROP_RADIUS = 80

  function isOverDropTarget ({ clientX, clientY }: PointerEvent) {
    if (!dropTarget?.isConnected) return false
    const { left, top, width, height } = dropTarget.getBoundingClientRect()
    return Math.hypot(clientX - (left + width / 2), clientY - (top + height / 2)) <= DROP_RADIUS
  }

  function calculatePosition (e: PointerEvent) {
    if (!isMiniplayer || e.pointerId !== activePointer) return
    if (firstX === 0) {
      firstX = e.offsetX
      firstY = e.offsetY
    } else if (!dragging && Math.hypot(firstX - e.offsetX, firstY - e.offsetY) > 5) {
      dragging = true
    }
    if (!dragging) return
    $bottom = e.offsetY - initialY + 'px'
    $right = e.offsetX - initialX + 'px'
    overDropTarget = isOverDropTarget(e)
  }

  function endHover () {
    if (!isMiniplayer) return
    activePointer = null
    dragging = false
    overDropTarget = false
    firstX = 0
    firstY = 0
  }

  let activePointer: number | null = null
  let initialX = 0
  let initialY = 0

  function startDragging ({ offsetX, offsetY, pointerId }: PointerEvent) {
    if (!isMiniplayer) return
    activePointer = pointerId
    initialX = offsetX
    initialY = offsetY
    firstX = 0
    firstY = 0
    dockedBottom = $bottom
    dockedRight = $right

    if (pointerId) wrapper.setPointerCapture(pointerId)
  }
  function endDragging (e: PointerEvent) {
    const { pointerId, clientX, clientY } = e
    if (!isMiniplayer || pointerId !== activePointer) return
    activePointer = null
    if (dragging && $hasActive && isOverDropTarget(e)) {
      $bottom = dockedBottom
      $right = dockedRight
      dragging = false
      overDropTarget = false
      wrapper.releasePointerCapture(pointerId)
      closePlayer()
      return
    }
    overDropTarget = false
    if (!dragging) openPlayer()
    const istop = window.innerHeight / 2 - clientY >= 0
    const isleft = window.innerWidth / 2 - clientX >= 0
    $bottom = istop ? '-100vb' : '0px'
    $right = isleft ? '-100vi' : '100%'
    dragging = false
    if (pointerId) wrapper.releasePointerCapture(pointerId)
  }
</script>

<div class={cn('size-full', isMiniplayer && 'z-[49] absolute top-0 left-0 pointer-events-none cursor-pointer touch-none')}
  bind:this={wrapper}
  on:pointerdown={startDragging}
  on:pointerup={endDragging}
  on:pointermove|self={calculatePosition}
  on:pointerleave|self={endHover}
  on:pointercancel={endHover}>
  <div class={cn(
    'w-full flex relative',
    isMiniplayer ? 'pointer-events-auto max-w-[22rem] px-4 absolute bottom-0 right-0 [&>*]:rounded-lg [&>*]:overflow-clip miniplayer transition-transform duration-[500ms] ease-[cubic-bezier(0.3,1.5,0.8,1)]' : 'size-full',
    dragging && isMiniplayer && 'dragging',
    overDropTarget && 'over-drop-target',
    !$isPlaying && !SUPPORTS.isAndroidTV && 'paused desktop:select:paused-show mobile:active:paused-show mobile:focus-visible:paused-show focus-within:paused-show'
  )} style:--top={$bottom} style:--left={$right}>
    {#if $active}
      {#await $active}
        <div class='relative w-full bg-black {isMiniplayer ? 'aspect-video' : 'h-full'}' on:click={openPlayer}>
          {#if $playerLoading}
            <LogoLoader media={$playerLoading.media} />
          {:else}
            <div class='absolute inset-0 grid place-items-center'>
              <div class='border-[3px] rounded-[50%] w-10 h-10 drop-shadow-lg border-transparent border-t-primary animate-spin' />
            </div>
          {/if}
        </div>
      {:then mediaInfo}
        {#if mediaInfo}
          <div class='size-full player-shell' use:playerEnter={!isMiniplayer && !$settings.legacyUI}>
            <Mediahandler {mediaInfo} />
          </div>
        {/if}
      {:catch error}
        {#if !isMiniplayer}
          <div class='w-full flex flex-col gap-2 justify-center items-center bg-background h-full text-center text-foreground'>
            Failed to load torrent.<br />
            <span class='text-muted-foreground text-sm'>{error instanceof Error ? error.message : 'Unknown error'}</span>
          </div>
        {/if}
      {/await}
    {/if}
  </div>
</div>

{#if isMiniplayer && dragging && $hasActive}
  <MiniplayerDropZone armed={overDropTarget} bind:target={dropTarget} />
{/if}

{#if $playerLoading && !$settings.legacyUI}
  <LoadingOverlay
    media={$playerLoading.media}
    x={$playerLoading.x}
    y={$playerLoading.y}
    hash={$playerLoading.hash}
    startedAt={$playerLoading.startedAt} />
{/if}

<style>
  @media (prefers-reduced-motion: no-preference) {
    :global(.player-enter) {
      transform-origin: 50% 50%;
      animation: player-grow 480ms cubic-bezier(0.22, 1, 0.36, 1) both;
    }

    @keyframes player-grow {
      from {
        opacity: 0;
        scale: 0.35;
        filter: blur(6px);
      }

      to {
        opacity: 1;
        scale: 1;
        filter: blur(0);
      }
    }
  }

  @property --top {
    syntax: '<length-percentage>';
    inherits: false;
    initial-value: 0px;
  }

  @property --left {
    syntax: '<length-percentage>';
    inherits: false;
    initial-value: 0px;
  }

  .paused {
    --padding-right: calc(100% - 3rem);
    --padding-left: calc(-100vi + 3rem);
  }
  .miniplayer {
    transform: translate3d(
      clamp(
        calc(var(--padding-left, -100vi + 100%)),
        var(--left),
        var(--padding-right, 0px)
      ),
      clamp(
        calc(-100vb + 100% + 1rem),
        var(--top),
        -1rem
      ),
      0
    );
  }

  /* the miniplayer melts toward the trash while it is over it */
  .miniplayer > :global(*) {
    transition: scale 450ms cubic-bezier(0.34, 1.8, 0.5, 1), opacity 200ms, border-radius 300ms;
  }

  .over-drop-target > :global(*) {
    scale: 0.6;
    opacity: 0.65;
    border-radius: 2.5rem !important;
  }

  .dragging {
    transform: translate3d(
      clamp(
        calc(-100vi + 10%),
        calc(-100vi + 100% + var(--left)),
        90%
      ),
      clamp(
        calc(-100vb + 10%),
        calc(-100vb + 100% + var(--top)),
        90%
      ),
      0
    ) !important;
  }
</style>
