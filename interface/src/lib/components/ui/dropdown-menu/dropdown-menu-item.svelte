<script lang='ts'>
  import { DropdownMenu as DropdownMenuPrimitive } from 'bits-ui'

  import { cn } from '#lib/utils'

  type $$Props = DropdownMenuPrimitive.ItemProps & {
    inset?: boolean
  }
  type $$Events = DropdownMenuPrimitive.ItemEvents

  let className: $$Props['class'] = undefined
  export let inset: $$Props['inset'] = undefined
  export { className as class }
</script>

<DropdownMenuPrimitive.Item
  class={cn(
    'data-[highlighted]:bg-foreground/10 data-[highlighted]:text-foreground relative flex min-h-10 cursor-default select-none items-center rounded-lg px-2.5 py-2 text-sm outline-hidden transition-colors data-[disabled]:pointer-events-none data-[disabled]:opacity-50',
    inset && 'pl-8',
    className
  )}
  on:click
  on:keydown
  on:focusin
  on:focusout
  on:pointerdown
  on:pointerleave
  on:pointermove
  {...$$restProps}
>
  <slot />
</DropdownMenuPrimitive.Item>
