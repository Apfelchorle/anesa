<script lang='ts'>
  import { Select as SelectPrimitive } from 'bits-ui'
  import CaretSort from 'svelte-radix/CaretSort.svelte'

  import { cn } from '#lib/utils'

  type $$Props = SelectPrimitive.TriggerProps
  type $$Events = SelectPrimitive.TriggerEvents

  let className: $$Props['class'] = ''
  export { className as class }

  function prevent (e: CustomEvent) {
    e.preventDefault()
    e.stopPropagation()
  }
</script>

<SelectPrimitive.Trigger
  class={cn(
    'glass-inset placeholder:text-muted-foreground flex h-10 w-full items-center justify-between whitespace-nowrap rounded-xl px-3 py-2 text-sm transition-[border-color,box-shadow,background-color] duration-200 focus-visible:border-ring/40 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring/50 aria-[invalid]:border-destructive disabled:cursor-not-allowed disabled:opacity-50 [&>span]:line-clamp-1',
    className
  )}
  {...$$restProps}
  on:keydown={prevent}
>
  <slot />
  <div>
    <CaretSort class='h-4 w-4 opacity-50' />
  </div>
</SelectPrimitive.Trigger>
