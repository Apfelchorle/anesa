<script lang='ts'>
  import { ToggleGroup as ToggleGroupPrimitive } from 'bits-ui'

  import { type ToggleVariants, getToggleGroupCtx } from './index.js'

  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import { toggleSurface } from '#lib/components/ui/toggle'
  import { settings } from '#lib/modules/settings'

  type $$Props = ToggleGroupPrimitive.ItemProps & ToggleVariants

  let className: $$Props['class'] = ''

  export { className as class }
  export let variant: $$Props['variant'] = 'default'
  export let size: $$Props['size'] = 'default'
  export let value: $$Props['value']

  const ctx = getToggleGroupCtx()

  $: modern = !$settings.legacyUI
  $: surface = toggleSurface(ctx.variant ?? variant, ctx.size ?? size, typeof className === 'string' ? className : '', modern)
</script>

<ToggleGroupPrimitive.Item
  class={surface.rootClass}
  {value}
  tabindex={0}
  {...$$restProps}
>
  {#if modern}<GlassBackdrop material={surface.material} className={surface.backdropClass} />{/if}
  <slot />
</ToggleGroupPrimitive.Item>
