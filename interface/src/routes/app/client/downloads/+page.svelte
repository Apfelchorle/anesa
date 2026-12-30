<script lang='ts'>
  import Download from '@lucide/svelte/icons/download'
  import ShieldAlert from '@lucide/svelte/icons/shield-alert'

  import HoldToConfirm from '#lib/components/ui/button/hold-to-confirm.svelte'
  import Glass from '#lib/components/ui/liquid-glass/Glass.svelte'
  import GlassCard from '#lib/components/ui/liquid-glass/GlassCard.svelte'
  import { TorrentsTable } from '#lib/components/ui/torrentclient'
  import { settings } from '#lib/modules/settings'

  const warnings = [
    'High CPU and memory usage. This can cause lag on lower-end devices.',
    'High network and bandwidth usage. This can slow down your connection.',
    'Torrents keep downloading in the background until you remove them.'
  ]

  $: modern = $settings.tabDesigns.downloads === 'modern' && !$settings.legacyUI
</script>

{#if $settings.backgroundDownloads}
  <TorrentsTable />
{:else if modern}
  <GlassCard class='rounded-3xl max-w-2xl' contentClass='p-6 sm:p-8 flex flex-col gap-5'>
    <div class='flex items-start gap-3.5'>
      <Glass as='div' material='tinted' class='bg-primary/20 grid size-11 shrink-0 place-items-center rounded-2xl text-primary'>
        <Download size={20} />
      </Glass>
      <div class='space-y-1'>
        <h3 class='text-lg font-bold tracking-tight'>Enabling Background Downloads</h3>
        <p class='text-sm text-muted-foreground'>Keep torrents running in the background while you browse or watch other episodes.</p>
      </div>
    </div>
    <ul class='space-y-2'>
      {#each warnings as warning (warning)}
        <Glass as='li' class='rounded-2xl px-3.5 py-2.5 flex items-start gap-2.5 text-sm text-foreground/90'>
          <ShieldAlert size={16} class='text-amber-400 shrink-0 mt-0.5' />
          <span>{warning}</span>
        </Glass>
      {/each}
    </ul>
    <div class='pt-1'>
      <HoldToConfirm
        label='I understand and wish to proceed'
        hint='Hold to accept'
        onconfirm={() => { $settings.backgroundDownloads = true }} />
    </div>
  </GlassCard>
{:else}
  <div class='p-5 flex flex-col gap-4'>
    <h3 class='text-lg font-bold'>Enabling Background Downloads</h3>
    <ul class='list-disc space-y-1 pl-5 text-sm text-muted-foreground'>
      {#each warnings as warning (warning)}
        <li>{warning}</li>
      {/each}
    </ul>
    <HoldToConfirm
      label='I understand and wish to proceed'
      hint='Hold to accept'
      onconfirm={() => { $settings.backgroundDownloads = true }} />
  </div>
{/if}
