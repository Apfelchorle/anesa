<script lang='ts'>
  import { Command as CommandPrimitive } from 'cmdk-sv'

  import { keywrap } from '#lib/modules/navigate'
  import { cn } from '#lib/utils'

  type $$Props = CommandPrimitive.ItemProps

  let className: $$Props['class'] = ''
  export { className as class }

  function click (e: KeyboardEvent) {
    const target = e.target as HTMLElement
    target.click()
  }
</script>

<CommandPrimitive.Item
  {...$$restProps}
  asChild={true}
  let:action
  let:attrs
>
  <div {...$$restProps} on:keydown={keywrap(click)} use:action {...attrs} tabindex={0} class={cn(
    'data-[selected=true]:bg-foreground/10 data-[selected=true]:text-foreground relative flex min-h-10 cursor-default select-none items-center rounded-lg px-2.5 py-2 text-sm outline-hidden transition-colors data-[disabled]:pointer-events-none data-[disabled]:opacity-50',
    className
  )}>
    <slot {action} {attrs} />
  </div>
</CommandPrimitive.Item>
