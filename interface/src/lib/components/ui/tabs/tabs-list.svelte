<script lang='ts'>
  import { Tabs as TabsPrimitive } from 'bits-ui'

  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import { cn } from '#lib/utils'

  type $$Props = TabsPrimitive.ListProps & {
    orientation?: 'horizontal' | 'vertical'
  }

  let className: $$Props['class'] = undefined
  export { className as class }
  export let orientation: 'horizontal' | 'vertical' = 'horizontal'
</script>

<TabsPrimitive.List
  class={cn(
    orientation === 'horizontal' ? 'h-9 items-center justify-center' : 'flex-col gap-1 max-w-72 w-full',
    'relative isolate text-muted-foreground rounded-xl p-1 inline-flex',
    className
  )}
  {...$$restProps}
>
  <GlassBackdrop />
  <div class='relative z-[1] inline-flex gap-1 items-center'><slot /></div>
</TabsPrimitive.List>
