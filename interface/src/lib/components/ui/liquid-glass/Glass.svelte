<script lang='ts'>
  // Mounts the upstream React GlassLayer (copied unchanged, MIT) onto any Svelte element.
  // GlassLayer is the kit's documented building block: the host carries `data-glass-host`
  // and the layer draws the real WebGL liquid glass behind the element's own content.
  import { createElement, type ComponentProps } from 'react'
  import { createPortal } from 'react-dom'
  import { createRoot, type Root } from 'react-dom/client'
  import { onMount } from 'svelte'

  import { GlassLayer, type GlassOptics, type GlassSurface } from '#lib/liquid-glass'
  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  type $$Props = {
    as?: string
    surface?: GlassSurface
    material?: 'clear' | 'tinted'
    tint?: number
    blur?: number
    optics?: GlassOptics
    look?: { amount?: number, color?: string, adaptive?: boolean }
    live?: boolean
    swell?: boolean
    pull?: boolean
    flash?: number
    pulse?: unknown
    pulseHold?: number
    floating?: boolean
    darkSurface?: GlassSurface
    fallback?: boolean
    class?: string
    id?: string
  } & Record<string, unknown>

  export let as: $$Props['as'] = 'div'
  export let surface: $$Props['surface'] = 'hybrid'
  export let material: $$Props['material'] = 'clear'
  export let tint: $$Props['tint'] = undefined
  export let blur: $$Props['blur'] = undefined
  export let optics: $$Props['optics'] = undefined
  export let look: $$Props['look'] = undefined
  export let live = false
  export let swell = false
  export let pull = false
  export let flash = 0
  export let pulse: $$Props['pulse'] = undefined
  export let pulseHold: $$Props['pulseHold'] = undefined
  export let floating = false
  export let darkSurface: $$Props['darkSurface'] = undefined
  export let fallback = true
  export let className: $$Props['class'] = ''
  export { className as class }

  let host: HTMLElement
  let root: Root | undefined
  let mounted = false
  let active = false

  // CSS look before WebGL draws (and the permanent look without WebGL2). The upstream
  // stylesheet clears background/border/shadow from the host once `data-glass-ready` is set.
  const fallbackClear = 'border border-white/15 bg-white/10 text-foreground shadow-lg backdrop-blur-xl data-[glass-tone=dark]:text-white data-[glass-tone=light]:text-neutral-900'

  $: glassProps = {
    material,
    surface,
    tint,
    blur,
    optics,
    look,
    live,
    swell,
    pull,
    flash,
    pulse,
    pulseHold,
    floating,
    darkSurface
  }

  function render () {
    if (!mounted || !root || !host) return
    root.render(createPortal(createElement(GlassLayer, glassProps as ComponentProps<typeof GlassLayer>), host))
  }

  function start () {
    if (root) return
    const mount = document.createElement('div')
    root = createRoot(mount)
    render()
  }

  function stop () {
    const old = root
    root = undefined
    queueMicrotask(() => old?.unmount())
  }

  onMount(() => {
    mounted = true
    active = !$settings.legacyUI
    if (active) start()
    return () => {
      mounted = false
      active = false
      stop()
    }
  })

  $: if (mounted && active !== !$settings.legacyUI) {
    active = !$settings.legacyUI
    if (active) start()
    else stop()
  }

  $: if (root) render()
</script>

<svelte:element
  this={as}
  bind:this={host}
  data-glass-host={active ? '' : undefined}
  class={cn(
    active && material === 'clear' && fallback && fallbackClear,
    !active && 'border border-border bg-card',
    className
  )}
  {...$$restProps}
  on:click
  on:dblclick
  on:contextmenu
  on:pointerdown
  on:pointerup
  on:pointermove
  on:pointerenter
  on:pointerleave
  on:pointercancel
  on:keydown
  on:keyup
  on:focus
  on:blur
  on:input
  on:change
  on:submit>
  <slot />
</svelte:element>
