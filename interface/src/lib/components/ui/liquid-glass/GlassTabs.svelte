<script lang='ts'>
  // Bridge to the upstream React GlassTabs segmented control (copied unchanged, MIT).
  import { createElement } from 'react'
  import { createRoot, type Root } from 'react-dom/client'
  import { onMount, tick } from 'svelte'

  import { GlassTabs } from '#lib/liquid-glass/glass-tabs'
  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  export let options: Array<{ value: string, label: string, 'aria-label'?: string }>
  export let value: string | null
  export let onValueChange: (value: string) => void
  export let ariaLabel = ''
  export let size: 'sm' | 'md' | 'lg' = 'md'
  export let orientation: 'horizontal' | 'vertical' = 'horizontal'
  export let surface: 'liquid' | 'frosted' | 'hybrid' | undefined = undefined
  export let className = ''

  let host: HTMLSpanElement
  let root: Root | undefined
  let mounted = false
  let active = false

  function render () {
    root?.render(createElement(GlassTabs, {
      options,
      value,
      onValueChange,
      'aria-label': ariaLabel,
      size,
      orientation,
      surface,
      className
    }))
  }

  function start () {
    if (root || !host) return
    root = createRoot(host)
    render()
  }

  function stop () {
    const old = root
    root = undefined
    queueMicrotask(() => old?.unmount())
  }

  onMount(() => {
    let disposed = false
    mounted = true
    active = !$settings.legacyUI
    if (active) tick().then(() => { if (!disposed && active) start() })
    return () => {
      disposed = true
      mounted = false
      active = false
      stop()
    }
  })

  $: if (mounted && active !== !$settings.legacyUI) {
    active = !$settings.legacyUI
    if (active) tick().then(() => { if (active) start() })
    else stop()
  }

  $: if (root) render()
</script>

{#if active}
  <span bind:this={host} class='contents' />
{:else}
  <span class={cn('inline-flex items-center gap-1 rounded-full border border-border bg-muted p-1', className)} role='radiogroup' aria-label={ariaLabel}>
    {#each options as option (option.value)}
      <button
        type='button'
        role='radio'
        aria-checked={value === option.value}
        class={cn(
          'rounded-full px-3 py-1 text-xs font-semibold transition-colors',
          value === option.value ? 'bg-primary text-primary-foreground' : 'text-muted-foreground hover:text-foreground'
        )}
        on:click={() => onValueChange(option.value)}>{option.label}</button>
    {/each}
  </span>
{/if}
