<script lang='ts'>
  import { Popover as PopoverPrimitive } from 'bits-ui'

  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import { cn, flyAndScale } from '#lib/utils'

  type $$Props = PopoverPrimitive.ContentProps

  let className: $$Props['class'] = ''
  export let transition: $$Props['transition'] = flyAndScale
  export let transitionConfig: $$Props['transitionConfig'] = {}
  export let align: $$Props['align'] = 'center'
  export let sideOffset: $$Props['sideOffset'] = 4
  export { className as class }
</script>

<PopoverPrimitive.Content
  {transition}
  {transitionConfig}
  {align}
  {sideOffset}
  {...$$restProps}
  class={cn(
    'isolate text-popover-foreground z-50 w-72 rounded-2xl p-4 outline-hidden',
    className
  )}
>
  <GlassBackdrop className='bg-popover/80' />
  <slot />
</PopoverPrimitive.Content>
