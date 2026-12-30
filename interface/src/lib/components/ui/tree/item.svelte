<script lang='ts'>
  import ChevronRight from '@lucide/svelte/icons/chevron-right'

  import { getMenuContext, getLevelContext } from './context.ts'

  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  const { state, setActive, setInactive } = getMenuContext()
  const levelStore = getLevelContext()

  export let id: string = crypto.randomUUID()

  export let active = false
  export let disabled = false
  $: level = $levelStore
  $: isActive = $state[level] === id
  $: showSubmenu = isActive

  $: activeSibling = $state[level]

  $: hasSub = $$slots.trigger

  function handleClick () {
    if (disabled) return
    if (hasSub) {
      isActive ? setInactive(level) : setActive(id, level)
    } else {
      setInactive(level)
    }
  }
</script>

<div class='relative'>
  <button class={cn('w-full flex select-none items-center py-2.5 leading-none font-bold text-sm outline-hidden cursor-pointer disabled:pointer-events-none disabled:opacity-40 text-left my-0.5', $settings.menuStyle === 'classic'
    ? 'rounded-sm pl-4 hover:bg-accent hover:text-accent-foreground'
    : 'relative isolate text-foreground rounded-lg px-3 transition-colors hover:bg-foreground/8 hover:text-foreground')}
    disabled={disabled}
    aria-disabled={disabled}
    on:click={handleClick}
    on:click
    class:!bg-primary={isActive || active} class:!text-background={isActive || active}
    class:opacity-30={activeSibling}
    data-open={isActive}>
    {#if $settings.menuStyle !== 'classic'}<GlassBackdrop />{/if}
    {#if hasSub}
      <slot name='trigger' />
      <ChevronRight class='ml-auto h-4 w-4 mx-2' />
    {:else}
      <slot />
    {/if}

  </button>

  {#if showSubmenu && hasSub}
    <slot />
  {/if}
</div>
