<script lang='ts'>
  import { DropdownMenu as DropdownMenuPrimitive } from 'bits-ui'

  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import { cn, flyAndScale } from '#lib/utils'

  type $$Props = DropdownMenuPrimitive.ContentProps

  let className: $$Props['class'] = undefined
  export let sideOffset: $$Props['sideOffset'] = 4
  export let transition: $$Props['transition'] = flyAndScale
  export let transitionConfig: $$Props['transitionConfig'] = undefined
  export { className as class }
</script>

<DropdownMenuPrimitive.Content
  {transition}
  {transitionConfig}
  {sideOffset}
  class={cn(
    'isolate text-popover-foreground z-50 min-w-[8rem] rounded-2xl p-1 focus:outline-hidden',
    className
  )}
  {...$$restProps}
  on:keydown
>
  <GlassBackdrop className='bg-popover/80' />
  <slot />
</DropdownMenuPrimitive.Content>
