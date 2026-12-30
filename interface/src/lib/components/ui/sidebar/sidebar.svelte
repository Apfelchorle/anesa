<script lang='ts'>
  import Menu from '@lucide/svelte/icons/menu'
  import X from '@lucide/svelte/icons/x'

  import { Button } from '../button'

  import { page } from '#lib/app-state'
  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import { breakpoints } from '#lib/utils'
  import { afterNavigate } from '$app/navigation'

  let open = false // 152 x 140

  afterNavigate(() => {
    open = false
  })

  let container: HTMLDivElement | undefined

  function outsideclick (node: HTMLDivElement) {
    const ctrl = new AbortController()

    node.addEventListener('click', e => {
      if (!container || e.composedPath().includes(container)) return
      open = false
    }, ctrl)

    return { destroy: () => ctrl.abort() }
  }

  $: isHome = $page.route.id === '/app/home'
</script>

<svelte:window use:outsideclick />

{#if !$breakpoints.md}
  <div class='relative isolate shrink-0 z-50 absolute left-4 bottom-4 max-w-[calc(100vw-2rem)] max-h-[calc(100vh-2rem)] overflow-y-auto rounded-2xl group-fullscreen/fullscreen:hidden' bind:this={container}>
    <GlassBackdrop className='bg-popover/80' />
    {#if open}
      <div class='p-2 grid grid-cols-3 gap-2 w-max'>
        <slot />
        <Button variant='ghost' class='px-2 relative shrink-0' size='icon-lg' aria-label='Close navigation menu' aria-expanded={open} on:click={() => { open = false }}>
          <X size={18} fill='currentColor' class='pointer-events-none' />
        </Button>
      </div>
    {:else}
      <div class='p-2'>
        <Button variant='ghost' class='px-2 relative shrink-0' size='icon-lg' aria-label='Open navigation menu' aria-expanded={open} on:click={() => { open = true }}>
          <Menu size={18} fill='currentColor' class='pointer-events-none' />
        </Button>
      </div>
    {/if}
  </div>
{:else}
  <div class='w-14 p-2 md:pl-0 flex flex-col z-10 shrink-0 {isHome ? 'bg-background' : '' } gap-2 group-fullscreen/fullscreen:hidden'>
    <slot />
  </div>
{/if}
