<script lang='ts'>
  import ChevronDown from '@lucide/svelte/icons/chevron-down'
  import ChevronUp from '@lucide/svelte/icons/chevron-up'
  import Users from '@lucide/svelte/icons/users'

  import Glass from '#lib/components/ui/liquid-glass/Glass.svelte'
  import { settings } from '#lib/modules/settings'
  import { server } from '#lib/modules/torrent'
  import { cn, fastPrettyBits } from '#lib/utils'

  const torrentstats = server.stats

  export let immersed: boolean
  $: modern = $settings.tabDesigns.player === 'modern' && !$settings.legacyUI
</script>

{#if !$settings.minimalPlayerUI}
  {#if modern}
    <div class={cn('absolute top-4 inset-x-0 flex justify-center pointer-events-none transition-[opacity,translate] duration-300', immersed && 'opacity-0 -translate-y-2')}>
      <Glass as='div' class='rounded-full px-4 py-1.5 flex items-center gap-4 text-xs font-semibold tabular-nums text-foreground/95'>
        <div class='flex items-center gap-1.5'>
          <Users size={14} class='text-primary' />
          <span>{$torrentstats.peers.seeders}</span>
        </div>
        <span class='h-3 w-px bg-white/15' />
        <div class='flex items-center gap-1.5'>
          <ChevronDown size={14} class='text-emerald-400' />
          <span>{fastPrettyBits($torrentstats.speed.down * 8)}/s</span>
        </div>
        <span class='h-3 w-px bg-white/15' />
        <div class='flex items-center gap-1.5'>
          <ChevronUp size={14} class='text-sky-400' />
          <span>{fastPrettyBits($torrentstats.speed.up * 8)}/s</span>
        </div>
      </Glass>
    </div>
  {:else}
    <div class='absolute top-0 flex w-full pointer-events-none justify-center gap-4 pt-3 items-center font-bold text-lg transition-opacity gradient-to-bottom delay-150 text-shadow-lg' class:opacity-0={immersed}>
      <div class='flex justify-center items-center gap-2'>
        <Users size={18} class='drop-shadow' />
        {$torrentstats.peers.seeders}
      </div>
      <div class='flex justify-center items-center gap-2'>
        <ChevronDown size={18} class='drop-shadow' />
        {fastPrettyBits($torrentstats.speed.down * 8)}/s
      </div>
      <div class='flex justify-center items-center gap-2'>
        <ChevronUp size={18} class='drop-shadow' />
        {fastPrettyBits($torrentstats.speed.up * 8)}/s
      </div>
    </div>
  {/if}
{/if}
