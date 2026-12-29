<script lang='ts'>
  import { Tabs as TabsPrimitive } from 'bits-ui'

  import { cn } from '#lib/utils'

  type $$Props = TabsPrimitive.TriggerProps & { indicator?: boolean }
  type $$Events = TabsPrimitive.TriggerEvents

  let className: $$Props['class'] = undefined
  export let value: $$Props['value']
  export let indicator: $$Props['indicator'] = false
  export { className as class }

  const tabKeys = new Set(['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Home', 'End'])

  function handleKeydown (event: CustomEvent<{ originalEvent: KeyboardEvent }>) {
    const original = event.detail?.originalEvent
    if (!original || !tabKeys.has(original.key)) return
    original.stopPropagation()
    event.stopPropagation()
  }
</script>

<TabsPrimitive.Trigger
  class={cn(
    'ring-offset-background focus-visible:ring-ring relative inline-flex items-center justify-center whitespace-nowrap rounded-lg px-3 py-1 text-sm font-medium transition-[background-color,border-color,color,box-shadow] duration-200 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring/60 focus-visible:ring-offset-2 disabled:pointer-events-none disabled:opacity-50',
    !indicator && 'data-[state=active]:bg-foreground/12 data-[state=active]:text-foreground data-[state=active]:shadow-[inset_0_1px_0_0_color-mix(in_srgb,white_12%,transparent)]',
    className
  )}
  {value}
  {...$$restProps}
  on:click
  on:keydown={handleKeydown}
  on:focus
>
  <slot />
</TabsPrimitive.Trigger>
