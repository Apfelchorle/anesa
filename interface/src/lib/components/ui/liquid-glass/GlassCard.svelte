<script lang='ts'>
  // Svelte host for the upstream React GlassCard (copied unchanged, MIT). The real WebGL
  // glass is rendered by GlassCard itself; Svelte content sits above it on a skipped layer.
  import { createElement } from 'react'

  import { GlassCard as UpstreamGlassCard } from '#lib/liquid-glass/glass-card'
  import { react } from '#lib/liquid-glass/bridge'
  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  import type { HTMLAttributes } from 'svelte/elements'

  type $$Props = HTMLAttributes<HTMLDivElement> & {
    surface?: 'liquid' | 'frosted' | 'hybrid' | 'clear'
    material?: 'clear' | 'tinted'
    tintAmount?: 'clear' | 'default' | 'tinted' | number
    tintColor?: string
    tint?: number
    blur?: number
    live?: boolean
    contentClass?: string
    cardClass?: string
  }

  export let surface: $$Props['surface'] = undefined
  export let material: $$Props['material'] = 'clear'
  export let tintAmount: $$Props['tintAmount'] = 'default'
  export let tintColor: $$Props['tintColor'] = undefined
  export let tint: $$Props['tint'] = undefined
  export let blur: $$Props['blur'] = undefined
  export let live = false
  export let contentClass = ''
  export let cardClass = ''
  let className: $$Props['class'] = ''
  export { className as class }

  $: active = !$settings.legacyUI
  $: glassCard = createElement(UpstreamGlassCard, {
    surface,
    material,
    tintAmount,
    tintColor,
    tint,
    blur,
    live,
    className: cn('absolute inset-0 h-full w-full rounded-[inherit]', cardClass)
  })
</script>

<div class={cn('relative isolate', !active && 'border border-border bg-card', className)} {...$$restProps}>
  {#if active}
    <div
      class='pointer-events-none absolute inset-0 rounded-[inherit]'
      aria-hidden='true'
      data-glass-skip
      use:react={{ element: glassCard, target: 'div', attrs: {} }} />
  {/if}
  <div class={cn('relative z-[1] h-full', contentClass)} data-glass-skip>
    <slot />
  </div>
</div>
