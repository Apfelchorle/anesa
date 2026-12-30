<script lang='ts'>
  import Activity from '@lucide/svelte/icons/activity'
  import ArrowDown from '@lucide/svelte/icons/arrow-down'
  import ArrowUp from '@lucide/svelte/icons/arrow-up'
  import Download from '@lucide/svelte/icons/download'
  import Users from '@lucide/svelte/icons/users'
  import { get } from 'svelte/store'
  import { DataBodyRow, Render, Subscribe, createRender, createTable } from 'svelte-headless-table'
  import { addSelectedRows, addSortBy } from 'svelte-headless-table/plugins'
  import { toast } from 'svelte-sonner'

  import Columnheader from '../columnheader.svelte'
  import { CheckboxCell } from '../library/cells'
  import { ProgressCell, SpeedCell } from '../peers/cells'

  import type { TorrentInfo } from 'native'

  import { Trash } from '#lib/components/icons/animated'
  import { Button } from '#lib/components/ui/button'
  import * as Dialog from '#lib/components/ui/dialog'
  import Glass from '#lib/components/ui/liquid-glass/Glass.svelte'
  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import GlassCard from '#lib/components/ui/liquid-glass/GlassCard.svelte'
  import * as Table from '#lib/components/ui/table'
  import { client } from '#lib/modules/anilist'
  import { hidePlayerLoading, rememberPlayerOrigin, showPlayerLoading } from '#lib/modules/playerLoading'
  import { settings } from '#lib/modules/settings'
  import { server } from '#lib/modules/torrent'
  import { cn, eta, fastPrettyBits, fastPrettyBytes } from '#lib/utils'
  import { goto } from '$app/navigation'

  $: modern = $settings.tabDesigns.downloads === 'modern' && !$settings.legacyUI

  const launchingTorrents = new Set<string>()

  async function playTorrent (hash: string, event?: MouseEvent) {
    if (launchingTorrents.has(hash)) return
    const entry = get(server.library).find(({ hash: entryHash }) => entryHash === hash)
    if (!entry?.mediaID) return
    launchingTorrents.add(hash)
    try {
      const media = await client.single(entry.mediaID)
      if (!media.data?.Media) return
      if (!get(server.downloaded).has(hash)) {
        const token = showPlayerLoading(media.data.Media, event, hash)
        const loading = server.playHash(hash, media.data.Media, entry.episode)
        loading?.then(() => hidePlayerLoading(token), () => hidePlayerLoading(token))
      } else {
        rememberPlayerOrigin(event)
        server.playHash(hash, media.data.Media, entry.episode)
      }
      await goto('/#/app/player')
    } finally {
      launchingTorrents.delete(hash)
    }
  }

  function isInteractiveTarget (target: EventTarget | null) {
    return target instanceof Element && !!target.closest('button, a, input, select, textarea, label, [role="button"], [role="checkbox"], [role="switch"]')
  }

  const torrents = server.activeTorrents

  const table = createTable(torrents, {
    select: addSelectedRows(),
    sort: addSortBy({ toggleOrder: ['asc', 'desc'] })
  })

  const columns = table.createColumns([
    table.column({
      accessor: 'name',
      header: 'Name',
      id: 'name',
      cell: ({ value }) => value || 'Unknown'
    }),
    table.column({
      accessor: 'progress',
      header: 'Progress',
      id: 'progress',
      cell: ({ value }) => createRender(ProgressCell, { value })
    }),
    table.column({
      accessor: row => row.speed.down,
      header: 'Down',
      id: 'down',
      cell: ({ value }) => createRender(SpeedCell, { value, type: 'download', compact: true })
    }),
    table.column({
      accessor: row => row.speed.up,
      header: 'Up',
      id: 'up',
      cell: ({ value }) => createRender(SpeedCell, { value, type: 'upload', compact: true })
    }),
    table.column({
      accessor: row => row.size.total,
      header: 'Size',
      id: 'size',
      cell: ({ value }) => fastPrettyBytes(value)
    }),
    table.column({
      accessor: row => row.size.downloaded,
      header: 'DL',
      id: 'downloaded',
      cell: ({ value }) => fastPrettyBytes(value)
    }),
    table.column({
      accessor: row => row.size.uploaded,
      header: 'UL',
      id: 'uploaded',
      cell: ({ value }) => fastPrettyBytes(value)
    }),
    table.column({
      accessor: row => row.time.remaining / 1000,
      header: 'ETA',
      id: 'eta',
      cell: ({ value }) => eta(value)
    }),
    table.column({
      accessor: row => row.peers.seeders,
      header: 'Seed',
      id: 'seeders'
    }),
    table.column({
      accessor: row => row.peers.leechers,
      header: 'Leech',
      id: 'leechers'
    }),
    table.display({
      id: 'select',
      header: (_, { pluginStates }) => {
        const { allPageRowsSelected } = pluginStates.select
        return createRender(CheckboxCell, {
          checked: allPageRowsSelected,
          'aria-label': 'Select all'
        })
      },
      cell: ({ row }, { pluginStates }) => {
        const { getRowState } = pluginStates.select
        const { isSelected } = getRowState(row)
        return createRender(CheckboxCell, {
          checked: isSelected,
          'aria-label': 'Select row'
        })
      },
      plugins: {
        sort: {
          disable: true
        }
      }
    })
  ])

  const tableModel = table.createViewModel(columns)

  const { headerRows, pageRows, tableAttrs, tableBodyAttrs, pluginStates } = tableModel

  const { selectedDataIds, someRowsSelected } = pluginStates.select
  $: selectedCount = $someRowsSelected ? Object.keys($selectedDataIds).length : 0
  $: totalDown = $torrents.reduce((sum, t) => sum + (t.speed?.down ?? 0), 0)
  $: totalUp = $torrents.reduce((sum, t) => sum + (t.speed?.up ?? 0), 0)
  $: totalPeers = $torrents.reduce((sum, t) => sum + (t.peers?.seeders ?? 0) + (t.peers?.leechers ?? 0), 0)

  function getSelected () {
    return Object.keys($selectedDataIds).map(id => $torrents[id as unknown as number]).filter(e => e) as TorrentInfo[]
  }

  function removeTorrents () {
    toast.promise(server.removeBackgroundDownloads(getSelected().map(({ hash }) => hash)).then(() => selectedDataIds.clear()), {
      loading: 'Removing from background downloads...',
      success: 'Removed from background downloads',
      error: e => {
        console.error(e)
        return 'Failed to remove from background downloads\n' + ('stack' in (e as object) ? (e as Error).stack : 'Unknown error')
      }
    })
  }
</script>

{#if modern}
  <div class='grid grid-cols-2 md:grid-cols-4 gap-3 pb-3'>
    <GlassCard class='rounded-2xl' contentClass='p-3.5 flex items-center gap-3'>
      <Glass as='div' material='tinted' class='bg-primary/20 grid size-9 shrink-0 place-items-center rounded-xl text-primary'>
        <Activity size={17} />
      </Glass>
      <div class='min-w-0'>
        <div class='text-[11px] font-bold uppercase tracking-wider text-muted-foreground'>Active</div>
        <div class='text-lg font-bold tabular-nums leading-tight'>{$torrents.length}</div>
      </div>
    </GlassCard>
    <GlassCard class='rounded-2xl' contentClass='p-3.5 flex items-center gap-3'>
      <Glass as='div' material='tinted' class='bg-emerald-500/20 grid size-9 shrink-0 place-items-center rounded-xl text-emerald-400'>
        <ArrowDown size={17} />
      </Glass>
      <div class='min-w-0'>
        <div class='text-[11px] font-bold uppercase tracking-wider text-muted-foreground'>Download</div>
        <div class='text-lg font-bold tabular-nums leading-tight truncate'>{fastPrettyBits(totalDown * 8)}/s</div>
      </div>
    </GlassCard>
    <GlassCard class='rounded-2xl' contentClass='p-3.5 flex items-center gap-3'>
      <Glass as='div' material='tinted' class='bg-sky-500/20 grid size-9 shrink-0 place-items-center rounded-xl text-sky-400'>
        <ArrowUp size={17} />
      </Glass>
      <div class='min-w-0'>
        <div class='text-[11px] font-bold uppercase tracking-wider text-muted-foreground'>Upload</div>
        <div class='text-lg font-bold tabular-nums leading-tight truncate'>{fastPrettyBits(totalUp * 8)}/s</div>
      </div>
    </GlassCard>
    <GlassCard class='rounded-2xl' contentClass='p-3.5 flex items-center gap-3'>
      <Glass as='div' material='tinted' class='bg-violet-500/20 grid size-9 shrink-0 place-items-center rounded-xl text-violet-400'>
        <Users size={17} />
      </Glass>
      <div class='min-w-0'>
        <div class='text-[11px] font-bold uppercase tracking-wider text-muted-foreground'>Peers</div>
        <div class='text-lg font-bold tabular-nums leading-tight'>{totalPeers}</div>
      </div>
    </GlassCard>
  </div>
{/if}

<div class={cn('flex items-center justify-between gap-2', modern ? 'pb-3' : 'justify-end pb-2')}>
  {#if modern}
    <div class='flex items-center gap-2'>
      {#if selectedCount}
        <Glass as='span' material='tinted' class='bg-primary/20 rounded-full px-3 py-1 text-xs font-semibold tabular-nums'>{selectedCount} selected</Glass>
      {:else}
        <span class='text-xs text-muted-foreground'>Click any row to open it in the player.</span>
      {/if}
    </div>
  {/if}
  <Dialog.Root portal='#root'>
    <Dialog.Trigger asChild let:builder>
      <Button
        variant='destructive'
        size={modern ? 'sm' : 'icon'}
        class={cn('border-0 animated-icon', modern && 'rounded-full h-9 px-3.5 gap-1.5 font-semibold disabled:opacity-40 hover:!bg-destructive/30 hover:text-destructive')}
        aria-label='Remove selected background downloads'
        builders={[builder]}
        disabled={!$someRowsSelected}>
        <Trash class={cn('size-4')} />
        {#if modern}
          <span>Remove</span>
        {/if}
      </Button>
    </Dialog.Trigger>
    <Dialog.Content class={cn('max-w-5xl flex flex-col !w-auto', modern && 'rounded-3xl')}>
      <Dialog.Header>
        <Dialog.Title>Remove from background downloads?</Dialog.Title>
        <Dialog.Description>
          You are about to remove {selectedCount} torrent(s) from background downloads. The saved files stay on your drive.
        </Dialog.Description>
        <ul class='text-xs text-muted-foreground pl-5 space-y-2 py-4 list-disc overflow-clip max-h-[50vh] overflow-y-auto'>
          {#each getSelected() as entry (entry.hash)}
            <li class='text-ellipsis text-nowrap max-w-full'>{entry.name}</li>
          {/each}
        </ul>
      </Dialog.Header>
      <Dialog.Footer>
        <Dialog.Close let:builder asChild>
          <Button variant='destructive' class={modern ? 'rounded-full' : ''} builders={[builder]} on:click={removeTorrents}>
            Remove
          </Button>
        </Dialog.Close>
        <Dialog.Close let:builder asChild>
          <Button variant='secondary' class={modern ? 'rounded-full' : ''} builders={[builder]}>Cancel</Button>
        </Dialog.Close>
      </Dialog.Footer>
    </Dialog.Content>
  </Dialog.Root>
</div>

<div class={cn('size-full overflow-clip contain-strict', modern ? 'relative isolate rounded-3xl' : 'rounded-md border')}>
  {#if modern}<GlassBackdrop className='bg-card/60' />{/if}
  <Table.Root {...$tableAttrs} class='max-h-full'>
    <Table.Header class='px-5'>
      {#each $headerRows as headerRow, i (i)}
        <Subscribe rowAttrs={headerRow.attrs()}>
          <Table.Row class={cn('sticky top-0 z-[2]', modern ? 'bg-background/60 backdrop-blur-xl border-b border-white/10' : 'bg-background')}>
            {#each headerRow.cells as cell (cell.id)}
              <Subscribe
                attrs={cell.attrs()}
                props={cell.props()}
                let:attrs
                let:props>
                <Table.Head {...attrs} class={cn('px-0 first:pl-2 h-12 last:pr-2', cell.id === 'name' && 'w-full')}>
                  <Columnheader {props}>
                    <Render of={cell.render()} />
                  </Columnheader>
                </Table.Head>
              </Subscribe>
            {/each}
          </Table.Row>
        </Subscribe>
      {/each}
    </Table.Header>
    <Table.Body {...$tableBodyAttrs} class='max-h-full overflow-y-scroll'>
      {#if $pageRows.length}
        {#each $pageRows as row (row.id)}
          <Subscribe rowAttrs={row.attrs()} let:rowAttrs>
            <Table.Row {...rowAttrs} class={cn('h-12 cursor-pointer', modern && 'transition-colors border-b border-white/5 hover:bg-white/[0.06]')} on:click={(e) => { if (row instanceof DataBodyRow && !isInteractiveTarget(e.target)) playTorrent(row.original.hash, e) }}>
              {#each row.cells as cell (cell.id)}
                <Subscribe attrs={cell.attrs()} let:attrs>
                  <Table.Cell {...attrs} class={cn(
                    'px-3 h-14 first:pl-4 last:pr-4 text-nowrap',
                    cell.id === 'name' && 'min-w-48 w-full text-wrap break-all font-medium',
                    cell.id === 'eta' && 'text-muted-foreground tabular-nums',
                    cell.id === 'size' && 'tabular-nums',
                    cell.id === 'downloaded' && 'tabular-nums',
                    cell.id === 'uploaded' && 'tabular-nums',
                    cell.id === 'select' && 'p-0 relative [&>div]:absolute'
                  )}>
                    <Render of={cell.render()} />
                  </Table.Cell>
                </Subscribe>
              {/each}
            </Table.Row>
          </Subscribe>
        {/each}
      {:else}
        <Table.Row>
          <Table.Cell colspan={columns.length} class='h-60 text-center'>
            <div class='flex flex-col items-center gap-3 text-muted-foreground'>
              {#if modern}
                <Glass as='div' class='grid size-12 place-items-center rounded-2xl text-primary'>
                  <Download size={22} />
                </Glass>
                <div class='text-sm font-semibold text-foreground'>No active downloads</div>
                <div class='text-xs text-muted-foreground max-w-xs'>Active background torrents will appear here with live progress and transfer speeds.</div>
              {:else}
                <div class='text-sm'>Active torrents appear here.</div>
              {/if}
            </div>
          </Table.Cell>
        </Table.Row>
      {/if}
    </Table.Body>
  </Table.Root>
</div>
