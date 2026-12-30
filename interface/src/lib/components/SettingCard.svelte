<script lang='ts'>
  import { tick } from 'svelte'

  import { Label } from '#lib/components/ui/label'
  import { cardId, settingsFilter, settingsTarget } from '#lib/modules/settings/search'
  import { cn } from '#lib/utils'
  export let title = ''
  export let description = ''
  export let unsupported = false

  const id = Math.trunc(Math.random() * Number.MAX_SAFE_INTEGER).toString() + title

  let className = ''

  export { className as class }

  let node: HTMLDivElement
  let found = false

  $: card = cardId(title)
  $: if ($settingsTarget === card && node) reveal()

  async function reveal () {
    settingsTarget.set('')
    found = true
    await tick()
    node.scrollIntoView({ block: 'center', behavior: 'smooth' })
    setTimeout(() => { found = false }, 2000)
  }
</script>

<div bind:this={node} class={cn('panel flex flex-col justify-between gap-4 rounded-2xl px-5 py-4 md:flex-row md:items-center', className, found && 'ring-2 ring-primary', $settingsFilter && !$settingsFilter.has(card) && 'hidden')}>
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
</div>
