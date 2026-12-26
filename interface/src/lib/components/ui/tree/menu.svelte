<script lang='ts'>
  import type { HTMLAttributes } from 'svelte/elements'

  import { cn } from '#lib/utils'

  type $$Props = HTMLAttributes<HTMLDivElement>

  let className: $$Props['class'] = ''
  export { className as class }
</script>

<div class={cn('glass-strong text-popover-foreground relative w-64 rounded-2xl z-50 p-1.5 focus:outline-hidden', className)} {...$$restProps}>
  <slot />
</div>
