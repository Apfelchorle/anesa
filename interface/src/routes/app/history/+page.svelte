<script lang='ts'>
  import Play from '@lucide/svelte/icons/play'
  import Search from '@lucide/svelte/icons/search'
  import Trash2 from '@lucide/svelte/icons/trash-2'
  import X from '@lucide/svelte/icons/x'
  import { toast } from 'svelte-sonner'

  import { searchStore } from '#lib'
  import { Button } from '#lib/components/ui/button'
  import { Load } from '#lib/components/ui/img'
  import { Input } from '#lib/components/ui/input'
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

  async function play (entry: HistoryEntry, episode: number, from: number) {
    const { data } = await anilist.single(entry.mediaId)
    const media = data?.Media
    if (!media) return toast.error('Could not load this series')
    if (episode > episodes(media)) return toast.info('There is no next episode yet')
    setAnimeProgress(media.id, { episode, currentTime: from, safeduration: entry.duration })
    searchStore.set({ media, episode })
  }
</script>

<div class='h-full min-w-0 grow overflow-y-auto p-4 md:p-10'>
  <div class='mx-auto flex w-full max-w-4xl flex-col gap-4'>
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
      <Input type='search' class='glass-strong pl-9' placeholder='Search watch history' aria-label='Search watch history' bind:value={query} />
    </div>

    {#if activityError}
      <p class='text-sm text-muted-foreground'>AniList activity could not be loaded.</p>
    {/if}

    {#each days as { label, entries } (label)}
      <h2 class='pt-2 text-base font-bold'>{label}</h2>
      {#each entries as row (row.source === 'local' ? `local:${row.mediaId}:${row.episode}` : `anilist:${row.id}`)}
        {@const info = episodeOf(row, details)}
        {@const episode = rowEpisode(row)}
        {@const spoiler = $settings.hideSpoilers && !(row.source === 'local' && isFinished(row))}
        <div class='glass-soft group relative flex w-full overflow-hidden'>
          <a href='/#/app/anime/{row.mediaId}' class='relative aspect-video w-32 shrink-0 self-stretch overflow-clip sm:w-52' aria-label={row.title}>
            <Load src={info?.image ?? row.cover} alt='' class={cn('size-full object-cover', spoiler && info?.image && 'blur-[6px]')} />
            {#if info?.length ?? info?.runtime}
              <div class='absolute bottom-1.5 right-1 rounded bg-accent/80 px-1 py-0.5 text-[9.6px] text-secondary-foreground'>{info.length ?? info.runtime}m</div>
            {/if}
            {#if row.source === 'local'}
              <div class='absolute inset-x-0 bottom-0 h-1 bg-foreground/20'>
                <div class='h-full bg-custom' style:width='{row.duration ? Math.min(100, row.currentTime / row.duration * 100) : 0}%' />
              </div>
            {/if}
            <div class='absolute inset-0 flex items-center justify-center transition-colors group-hover:bg-background/40'>
              <Play class='size-6 opacity-0 transition-opacity group-hover:opacity-100' fill='currentColor' />
            </div>
          </a>
          <div class='flex min-w-0 grow flex-col gap-1 px-4 py-3'>
            <a href='/#/app/anime/{row.mediaId}' class='line-clamp-1 text-[12.8px] font-bold hover:underline'>
              {episode === undefined ? row.title : `${episode}. ${(!spoiler && info?.title?.en) || 'Episode ' + episode}`}
            </a>
            <span class='line-clamp-1 text-xs text-muted-foreground'>{row.title}{row.source === 'anilist' ? ` · AniList: ${row.status}` : ''}</span>
            {#if !spoiler}
              <p class='line-clamp-2 text-[9.6px] text-muted-foreground'>{notes(info?.summary ?? info?.overview ?? '')}</p>
            {/if}
            <div class='mt-auto flex flex-wrap items-center gap-1 pt-1'>
              <span class='mr-auto text-[9.6px]'>{since(new Date(row.watchedAt))}</span>
              {#if row.source === 'local'}
                {#if isFinished(row)}
                  <Button size='xs' on:click={() => row.source === 'local' && play(row, row.episode + 1, 0)}>Next episode</Button>
                  <Button size='xs' variant='secondary' on:click={() => row.source === 'local' && play(row, row.episode, 0)}>Play again</Button>
                {:else}
                  <Button size='xs' on:click={() => row.source === 'local' && play(row, row.episode, row.currentTime)}>Resume</Button>
                {/if}
                <Button size='xs' variant='ghost' aria-label='Remove from history' on:click={() => removeWatch(row.mediaId, row.episode)}>
                  <X class='size-3.5' />
                </Button>
              {/if}
            </div>
          </div>
        </div>
      {/each}
    {:else}
      <p class='py-10 text-center text-sm text-muted-foreground'>{rows.length ? 'No history matches your search.' : 'Nothing watched yet.'}</p>
    {/each}
  </div>
</div>
