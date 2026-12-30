<script lang='ts'>
  import Clock from '@lucide/svelte/icons/clock'
  import Play from '@lucide/svelte/icons/play'
  import Search from '@lucide/svelte/icons/search'
  import Trash2 from '@lucide/svelte/icons/trash-2'
  import X from '@lucide/svelte/icons/x'
  import { toast } from 'svelte-sonner'

  import { searchStore } from '#lib'
  import { Button } from '#lib/components/ui/button'
  import { Load } from '#lib/components/ui/img'
  import { Input } from '#lib/components/ui/input'
  import Glass from '#lib/components/ui/liquid-glass/Glass.svelte'
  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import GlassCard from '#lib/components/ui/liquid-glass/GlassCard.svelte'
  import { episodes, notes } from '#lib/modules/anilist'
  import anilist from '#lib/modules/anilist/client'
  import { ViewerActivity } from '#lib/modules/anilist/queries'
  import { episodes as fetchEpisodes } from '#lib/modules/anizip'
  import { settings } from '#lib/modules/settings'
  import { clearWatchHistory, dayLabel, isFinished, matchesHistory, mergeHistory, removeWatch, rowEpisode, watchHistory, type ActivityEntry, type HistoryEntry, type HistoryRow } from '#lib/modules/watchHistory'
  import { setAnimeProgress } from '#lib/modules/watchProgress'
  import { cn, since } from '#lib/utils'

  const viewerID = anilist.viewerID

  let query = ''

  // episode artwork and titles, fetched once per series
  let details: Record<number, Awaited<ReturnType<typeof fetchEpisodes>> | undefined> = {}
  const requested = new Set<number>()

  function loadDetails (entries: HistoryRow[]) {
    for (const { mediaId } of entries) {
      if (requested.has(mediaId)) continue
      requested.add(mediaId)
      loadSeries(mediaId)
    }
  }

  // apart from the loop, so its callback doesn't close over `details` there
  function loadSeries (mediaId: number) {
    // without it the row keeps the series cover
    fetchEpisodes(mediaId).then(data => { details = { ...details, [mediaId]: data } }).catch(() => {})
  }

  function episodeOf (row: HistoryRow, known: typeof details) {
    const episode = rowEpisode(row)
    return episode === undefined ? undefined : known[row.mediaId]?.episodes?.[episode]
  }

  let activity: ActivityEntry[] = []
  let activityError = false

  $: loadActivity($viewerID)

  async function loadActivity (userId: number | undefined) {
    activity = []
    activityError = false
    if (!userId) return
    const { data, error } = await anilist.client.query(ViewerActivity, { userId }, { requestPolicy: 'network-only' })
    if (error) activityError = true
    activity = (data?.Page?.activities ?? []).flatMap(a => {
      // the union also has message and text activities, which arrive empty
      if (!a || !('media' in a) || !a.media) return []
      return [{ id: a.id, mediaId: a.media.id, title: a.media.title?.userPreferred ?? 'TBA', cover: a.media.coverImage?.medium ?? '', status: a.status ?? '', progress: a.progress, watchedAt: a.createdAt * 1000 }]
    })
  }

  $: rows = mergeHistory($watchHistory, activity)
  $: loadDetails(rows)

  $: shown = rows.filter(row => matchesHistory(row, query, episodeOf(row, details)?.title?.en))
  $: days = shown.reduce<Array<{ label: string, entries: HistoryRow[] }>>((groups, row) => {
    const label = dayLabel(row.watchedAt)
    const last = groups[groups.length - 1]
    if (last?.label === label) last.entries.push(row)
    else groups.push({ label, entries: [row] })
    return groups
  }, [])

  $: modern = $settings.tabDesigns.history === 'modern' && !$settings.legacyUI

  async function play (entry: HistoryEntry, episode: number, from: number) {
    const { data } = await anilist.single(entry.mediaId)
    const media = data?.Media
    if (!media) return toast.error('Could not load this series')
    if (episode > episodes(media)) return toast.info('There is no next episode yet')
    setAnimeProgress(media.id, { episode, currentTime: from, safeduration: entry.duration })
    searchStore.set({ media, episode })
  }
</script>

<div class='h-full min-w-0 grow overflow-y-auto p-4 md:p-8'>
  <div class='mx-auto flex w-full max-w-4xl flex-col gap-4'>
    {#if modern}
      <Glass as='div' class='rounded-3xl p-5 flex flex-wrap items-center justify-between gap-4'>
        <div class='space-y-1'>
          <div class='flex items-center gap-2.5'>
            <h1 class='text-2xl font-bold tracking-tight'>Watch History</h1>
            {#if rows.length}
              <Glass as='span' material='tinted' class='bg-primary/20 rounded-full px-2.5 py-0.5 text-xs font-bold tabular-nums'>{rows.length}</Glass>
            {/if}
          </div>
          <p class='text-sm text-muted-foreground'>Episodes played on this device{$viewerID ? ', and your AniList activity' : ''}.</p>
        </div>
        <Button
          variant='ghost'
          size='sm'
          class='rounded-full h-9 px-4 gap-1.5 font-semibold disabled:opacity-40 hover:!bg-destructive/20 hover:text-destructive'
          disabled={!$watchHistory.length}
          on:click={clearWatchHistory}>
          <Trash2 class='size-4' />
          Clear
        </Button>
      </Glass>

      <div class='sticky top-2 z-20'>
        <Glass as='div' class='rounded-full flex items-center gap-2 px-4 h-12'>
          <Search class='size-4 shrink-0 text-muted-foreground' />
          <input
            type='search'
            class='h-full min-w-0 flex-1 bg-transparent text-sm font-medium outline-hidden placeholder:text-muted-foreground/70'
            placeholder='Search watch history…'
            aria-label='Search watch history'
            bind:value={query} />
          {#if query}
            <button
              type='button'
              aria-label='Clear history search'
              class='grid size-7 shrink-0 place-items-center rounded-full bg-foreground/10 text-muted-foreground hover:text-foreground'
              on:click={() => { query = '' }}>
              <X size={14} />
            </button>
          {/if}
          {#if query && shown.length !== rows.length}
            <Glass as='span' material='tinted' class='bg-primary/20 rounded-full px-2.5 py-0.5 text-[11px] font-semibold tabular-nums shrink-0'>{shown.length}</Glass>
          {/if}
        </Glass>
      </div>
    {:else}
      <div class='flex flex-wrap items-center justify-between gap-3'>
        <div class='space-y-1'>
          <h1 class='text-2xl font-bold'>Watch History</h1>
          <p class='text-sm text-muted-foreground'>Episodes played on this device{$viewerID ? ', and your AniList activity' : ''}.</p>
        </div>
        <Button variant='ghost' size='sm' disabled={!$watchHistory.length} on:click={clearWatchHistory}>
          <Trash2 class='mr-1 size-4' />
          Clear
        </Button>
      </div>

      <div class='sticky top-0 z-20'>
        <Search class='pointer-events-none absolute left-3 top-1/2 z-10 size-4 -translate-y-1/2 text-muted-foreground' />
        <Input type='search' class='pl-9' placeholder='Search watch history' aria-label='Search watch history' bind:value={query} />
      </div>
    {/if}

    {#if activityError}
      {#if modern}
        <Glass as='p' class='text-sm text-muted-foreground rounded-2xl px-4 py-2.5'>AniList activity could not be loaded.</Glass>
      {:else}
        <p class='text-sm text-muted-foreground'>AniList activity could not be loaded.</p>
      {/if}
    {/if}

    {#each days as { label, entries } (label)}
      {#if modern}
        <div class='pt-2 flex items-center gap-2'>
          <Glass as='span' class='inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-xs font-bold tracking-wide text-foreground/90'>
            <Clock size={12} class='text-primary' />
            {label}
          </Glass>
          <span class='text-[11px] text-muted-foreground tabular-nums'>{entries.length}</span>
        </div>
      {:else}
        <h2 class='pt-2 text-base font-bold'>{label}</h2>
      {/if}
      {#each entries as row (row.source === 'local' ? `local:${row.mediaId}:${row.episode}` : `anilist:${row.id}`)}
        {@const info = episodeOf(row, details)}
        {@const episode = rowEpisode(row)}
        {@const spoiler = $settings.hideSpoilers && !(row.source === 'local' && isFinished(row))}
        <div class={cn(
          'group relative flex w-full overflow-hidden',
          modern
            ? 'isolate rounded-2xl p-2.5 gap-3 transition-transform duration-200 hover:-translate-y-0.5'
            : 'glass-soft relative'
        )}>
          {#if modern}<GlassBackdrop className='bg-card/60' />{/if}
          <a href='/#/app/anime/{row.mediaId}' class={cn(
            'relative aspect-video shrink-0 self-stretch overflow-clip',
            modern ? 'w-32 sm:w-52 rounded-xl' : 'w-32 sm:w-52'
          )} aria-label={row.title}>
            <Load src={info?.image ?? row.cover} alt='' class={cn('size-full object-cover transition-transform duration-300', modern && 'group-hover:scale-105', spoiler && info?.image && 'blur-[6px]')} />
            {#if info?.length ?? info?.runtime}
              <div class={cn(
                'absolute bottom-1.5 right-1.5 px-1.5 py-0.5 text-[10px] font-semibold tabular-nums',
                modern ? 'isolate rounded-full text-foreground' : 'rounded bg-accent/80 text-[9.6px] text-secondary-foreground'
              )}>
                {#if modern}<GlassBackdrop />{/if}
                {info.length ?? info.runtime}m
              </div>
            {/if}
            {#if row.source === 'local'}
              <div class={cn('absolute inset-x-0 bottom-0 bg-foreground/20', modern ? 'h-1.5' : 'h-1')}>
                <div class={cn('h-full bg-custom', modern && 'shadow-[0_0_8px_var(--custom)]')} style:width='{row.duration ? Math.min(100, row.currentTime / row.duration * 100) : 0}%' />
              </div>
            {/if}
            <div class='absolute inset-0 flex items-center justify-center transition-colors group-hover:bg-background/35'>
              {#if modern}
                <Glass as='div' material='tinted' class='bg-primary text-primary-foreground grid size-10 place-items-center rounded-full opacity-0 scale-90 transition-all duration-200 group-hover:opacity-100 group-hover:scale-100'>
                  <Play class='size-4 ml-0.5' fill='currentColor' />
                </Glass>
              {:else}
                <Play class='size-6 opacity-0 transition-opacity group-hover:opacity-100' fill='currentColor' />
              {/if}
            </div>
          </a>
          <div class={cn('flex min-w-0 grow flex-col gap-1', modern ? 'py-1 pr-1' : 'px-4 py-3')}>
            <a href='/#/app/anime/{row.mediaId}' class={cn('line-clamp-1 font-bold hover:underline', modern ? 'text-sm' : 'text-[12.8px]')}>
              {episode === undefined ? row.title : `${episode}. ${(!spoiler && info?.title?.en) || 'Episode ' + episode}`}
            </a>
            <span class='line-clamp-1 text-xs text-muted-foreground'>{row.title}{row.source === 'anilist' ? ` · AniList: ${row.status}` : ''}</span>
            {#if !spoiler}
              <p class={cn('line-clamp-2 text-muted-foreground', modern ? 'text-xs' : 'text-[9.6px]')}>{notes(info?.summary ?? info?.overview ?? '')}</p>
            {/if}
            <div class='mt-auto flex flex-wrap items-center gap-1.5 pt-1.5'>
              <span class={cn('mr-auto text-muted-foreground', modern ? 'text-[11px] font-medium' : 'text-[9.6px]')}>{since(new Date(row.watchedAt))}</span>
              {#if row.source === 'local'}
                {#if isFinished(row)}
                  <Button size='xs' class={modern ? 'rounded-full px-3 h-7' : ''} on:click={() => row.source === 'local' && play(row, row.episode + 1, 0)}>Next episode</Button>
                  <Button size='xs' variant='secondary' class={modern ? 'rounded-full px-3 h-7' : ''} on:click={() => row.source === 'local' && play(row, row.episode, 0)}>Play again</Button>
                {:else}
                  <Button size='xs' class={modern ? 'rounded-full px-3 h-7' : ''} on:click={() => row.source === 'local' && play(row, row.episode, row.currentTime)}>Resume</Button>
                {/if}
                <Button size='xs' variant='ghost' class={modern ? 'rounded-full size-7 p-0 hover:!bg-destructive/20 hover:text-destructive' : ''} aria-label='Remove from history' on:click={() => removeWatch(row.mediaId, row.episode)}>
                  <X class='size-3.5' />
                </Button>
              {/if}
            </div>
          </div>
        </div>
      {/each}
    {:else}
      {#if modern}
        <GlassCard class='rounded-3xl' contentClass='py-12 px-6 flex flex-col items-center gap-2.5 text-center'>
          <Glass as='div' class='grid size-12 place-items-center rounded-2xl text-primary'>
            <Clock size={22} />
          </Glass>
          <div class='text-sm font-bold'>{rows.length ? 'No matching history' : 'Nothing watched yet'}</div>
          <div class='text-xs text-muted-foreground max-w-xs'>{rows.length ? 'Try another search term to find episodes you watched.' : 'Episodes you watch will appear here with resume progress.'}</div>
        </GlassCard>
      {:else}
        <p class='py-10 text-center text-sm text-muted-foreground'>{rows.length ? 'No history matches your search.' : 'Nothing watched yet.'}</p>
      {/if}
    {/each}
  </div>
</div>
