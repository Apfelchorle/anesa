<script lang='ts'>
  import { Drawer as DrawerPrimitive } from 'vaul-svelte'

  import DrawerOverlay from './drawer-overlay.svelte'

  import { cn } from '#lib/utils'

  type $$Props = DrawerPrimitive.ContentProps

  let className: $$Props['class'] = undefined
  export { className as class }
</script>

<DrawerPrimitive.Portal>
  <DrawerOverlay />
  <DrawerPrimitive.Content
    class={cn(
      'glass-strong fixed inset-x-0 bottom-0 z-50 mt-24 flex h-auto flex-col rounded-t-2xl border-b-0 bg-clip-padding',
      className
    )}
    {...$$restProps}>
    <slot />
  </DrawerPrimitive.Content>
</DrawerPrimitive.Portal>
