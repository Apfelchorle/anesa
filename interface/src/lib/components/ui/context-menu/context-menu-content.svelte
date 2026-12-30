<script lang='ts'>
  import { ContextMenu as ContextMenuPrimitive } from 'bits-ui'

  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import { cn, flyAndScale } from '#lib/utils'

  type $$Props = ContextMenuPrimitive.ContentProps

  let className: $$Props['class'] = undefined
  export let transition: $$Props['transition'] = flyAndScale
  export let transitionConfig: $$Props['transitionConfig'] = undefined
  export { className as class }
</script>

<ContextMenuPrimitive.Content
  {transition}
  {transitionConfig}
  class={cn(
    'isolate text-popover-foreground z-50 min-w-[8rem] rounded-2xl p-1 focus:outline-hidden',
    className
  )}
  {...$$restProps}
  on:keydown
>
  <GlassBackdrop className='bg-popover/80' />
  <slot />
</ContextMenuPrimitive.Content>
