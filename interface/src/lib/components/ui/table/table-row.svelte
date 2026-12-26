<script lang='ts'>
  import type { HTMLAttributes } from 'svelte/elements'

  import { cn } from '#lib/utils'

  type $$Props = HTMLAttributes<HTMLTableRowElement> & {
    'data-state'?: unknown
  }

  let className: $$Props['class'] = undefined
  export { className as class }
</script>

<tr
  class={cn(
    'hover:bg-foreground/8 data-[state=selected]:bg-foreground/10 border-b border-foreground/8 transition-colors',
    className
  )}
  {...$$restProps}
  on:click
  on:keydown
>
  <slot />
</tr>
