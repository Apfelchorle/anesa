<script lang='ts'>
  import { Label } from '#lib/components/ui/label'
  import GlassCard from '#lib/components/ui/liquid-glass/GlassCard.svelte'
  import { cn } from '#lib/utils'
  export let title = ''
  export let description = ''
  export let unsupported = false

  const id = Math.trunc(Math.random() * Number.MAX_SAFE_INTEGER).toString() + title

  let className = ''

  export { className as class }
</script>

<GlassCard surface='clear' class='rounded-2xl' contentClass={cn('flex flex-col justify-between gap-4 px-5 py-4 md:flex-row md:items-center', className)}>
  <Label for={id} class='space-y-1 block leading-[unset] grow'>
    <div class='font-bold flex items-center gap-2'>
      {title}
      {#if unsupported}
        <span class='rounded bg-amber-500/15 px-1.5 py-0.5 text-[10px] font-bold uppercase tracking-wide text-amber-500'>Not supported</span>
      {/if}
    </div>
    <div class='text-muted-foreground text-xs whitespace-pre-wrap block'>{description}</div>
  </Label>
  <slot {id} />
</GlassCard>
