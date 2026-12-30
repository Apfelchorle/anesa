<script lang='ts'>
  import { Switch } from '#lib/components/ui/switch'
  import { cn } from '#lib/utils'

  export let id: string
  export let label: string
  export let description = ''
  export let checked: boolean
</script>

<div class={cn('group flex min-h-[3.25rem] items-center justify-between gap-3 rounded-md border border-border/70 bg-background/40 px-3 py-2.5 transition-[background-color,border-color] duration-200 ease-out hover:border-primary/30 hover:bg-accent/60')}>
  <label for={id} class='flex min-w-0 flex-1 cursor-pointer flex-col gap-0.5'>
    <span class='text-sm font-semibold leading-4 text-foreground'>{label}</span>
    {#if description}
      <span class='text-[11px] leading-4 text-muted-foreground'>{description}</span>
    {/if}
  </label>
  <Switch {id} bind:checked hideState />
</div>
