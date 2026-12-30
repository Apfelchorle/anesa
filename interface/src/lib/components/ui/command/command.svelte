<script lang='ts'>
  import { Command as CommandPrimitive } from 'cmdk-sv'

  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import { cn } from '#lib/utils'

  type $$Props = CommandPrimitive.CommandProps

  export let value: $$Props['value'] = ''

  let className: $$Props['class'] = ''
  export { className as class }
</script>

<CommandPrimitive.Root
  class={cn(
    'isolate text-popover-foreground flex size-full flex-col overflow-hidden rounded-2xl max-h-[clamp(0px,20rem,60lvh)]',
    className
  )}
  bind:value
  {...$$restProps}
>
  <GlassBackdrop className='bg-popover/80' />
  <div class='relative z-[1] flex size-full flex-col overflow-hidden'><slot /></div>
</CommandPrimitive.Root>
