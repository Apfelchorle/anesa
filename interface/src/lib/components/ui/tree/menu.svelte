<script lang='ts'>
  import type { HTMLAttributes } from 'svelte/elements'

  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  type $$Props = HTMLAttributes<HTMLDivElement>

  let className: $$Props['class'] = ''
  export { className as class }
</script>

<div class={cn('text-popover-foreground relative w-64 z-50 focus:outline-hidden', $settings.menuStyle === 'classic'
  ? 'bg-background rounded-md border p-1 shadow-md has-[>[data-open=true]]:bg-background/30'
  : 'isolate rounded-2xl p-1.5', className)} {...$$restProps}>
  {#if $settings.menuStyle !== 'classic'}<GlassBackdrop className='bg-popover/80' />{/if}
  <div class='relative z-[1]'><slot /></div>
</div>
