<script lang='ts'>
  import type { HTMLAttributes } from 'svelte/elements'

  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  type $$Props = HTMLAttributes<HTMLDivElement>

  let className: $$Props['class'] = ''
  export { className as class }
</script>

<div class={cn('text-popover-foreground relative w-64 z-50 focus:outline-hidden', $settings.menuStyle === 'classic'
  ? 'bg-background rounded-md border p-1 shadow-md has-[>[data-open=true]]:bg-background/30'
  : 'glass-strong rounded-2xl p-1.5', className)} {...$$restProps}>
  <slot />
</div>
