<script lang='ts'>
  // Real Liquid Glass behind arbitrary content (dialogs, popovers, sheets, rows) without
  // changing the element the content lives in. The host is an absolute layer inside the
  // caller's `relative isolate` container; upstream GlassLayer draws the glass into it.
  import { createElement } from 'react'

  import { GlassLayer, type GlassOptics, type GlassSurface } from '#lib/liquid-glass'
  import { react } from '#lib/liquid-glass/bridge'
  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  export let surface: GlassSurface = 'hybrid'
  export let material: 'clear' | 'tinted' = 'clear'
  export let tint: number | undefined = undefined
  export let blur: number | undefined = undefined
  export let optics: GlassOptics | undefined = undefined
  export let live = false
  export let swell = false
  export let pull = false
  export let floating = false
  export let className = ''

  $: active = !$settings.legacyUI
  $: layer = createElement(GlassLayer, {
    surface,
    material,
    tint,
    blur,
    optics,
    live,
    swell,
    pull,
    floating
  })
</script>

{#if active}
  <div
    class={cn('pointer-events-none absolute inset-0 -z-10 rounded-[inherit] border border-white/15 bg-white/10 shadow-lg backdrop-blur-xl', className)}
    aria-hidden='true'
    data-glass-skip
    use:react={{ element: layer, target: 'div', attrs: {} }} />
{:else}
  <div class={cn('pointer-events-none absolute inset-0 -z-10 rounded-[inherit] border border-border bg-popover', className)} aria-hidden='true' data-glass-skip />
{/if}
