<script lang='ts'>
  import { Toggle as TogglePrimitive } from 'bits-ui'

  import { type Size, type Variant, toggleSurface } from './index.js'

  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import { settings } from '#lib/modules/settings'

  type $$Props = TogglePrimitive.Props & {
    variant?: Variant
    size?: Size
    class?: string
  }
  type $$Events = TogglePrimitive.Events

  let className: $$Props['class'] = undefined
  export let variant: $$Props['variant'] = 'default'
  export let size: $$Props['size'] = 'default'
  export let pressed: $$Props['pressed'] = undefined
  export { className as class }

  $: modern = !$settings.legacyUI
  $: surface = toggleSurface(variant, size, typeof className === 'string' ? className : '', modern)
</script>

<TogglePrimitive.Root
  bind:pressed
  class={surface.rootClass}
  {...$$restProps}
  on:click
  on:keydown
>
  {#if modern}<GlassBackdrop material={surface.material} className={surface.backdropClass} />{/if}
  <slot />
</TogglePrimitive.Root>
