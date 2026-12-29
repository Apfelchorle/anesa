<script lang='ts'>
  import Trash2 from '@lucide/svelte/icons/trash-2'
  import { toast } from 'svelte-sonner'

  import { searchStore } from '#lib'
  import { Button } from '#lib/components/ui/button'
  import { Load } from '#lib/components/ui/img'
  import { episodes } from '#lib/modules/anilist'
  import anilist from '#lib/modules/anilist/client'
  import { ViewerActivity } from '#lib/modules/anilist/queries'
  import { clearWatchHistory, isFinished, mergeHistory, removeWatch, watchHistory, type ActivityEntry, type HistoryEntry } from '#lib/modules/watchHistory'
  import { setAnimeProgress } from '#lib/modules/watchProgress'
  import { since } from '#lib/utils'

  const viewerID = anilist.viewerID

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
  <div class='mx-auto flex w-full max-w-2xl flex-col gap-4'>
    <div class='flex items-start justify-between gap-4'>
      <div class='space-y-1'>
        <h1 class='text-2xl font-bold'>Watch History</h1>
        <p class='text-sm text-muted-foreground'>Episodes played on this device{$viewerID ? ', and your AniList activity' : ''}.</p>
      </div>
      <Button variant='ghost' size='sm' disabled={!$watchHistory.length} on:click={clearWatchHistory}>
        <Trash2 class='mr-1 size-4' />
        Clear
      </Button>
    </div>

    {#if activityError}
      <p class='text-sm text-muted-foreground'>AniList activity could not be loaded.</p>
    {/if}

    {#each rows as row (row.source === 'local' ? `local:${row.mediaId}:${row.episode}` : `anilist:${row.id}`)}
      <div class='panel flex gap-3 p-2'>
        <a href='/#/app/anime/{row.mediaId}' class='shrink-0'>
          <Load src={row.cover} alt='' class='h-20 w-14 rounded object-cover' />
        </a>
        <div class='flex min-w-0 grow flex-col justify-center gap-1'>
          <a href='/#/app/anime/{row.mediaId}' class='line-clamp-1 text-sm font-semibold hover:underline'>{row.title}</a>
          <span class='text-xs text-muted-foreground'>
            {#if row.source === 'local'}
              Episode {row.episode} · {since(new Date(row.watchedAt))}
            {:else}
              AniList: {row.status} {row.progress ?? ''} · {since(new Date(row.watchedAt))}
            {/if}
          </span>
          {#if row.source === 'local'}
            <div class='h-1 w-full overflow-hidden rounded bg-foreground/10'>
              <div class='h-full bg-primary' style:width='{row.duration ? Math.min(100, row.currentTime / row.duration * 100) : 0}%' />
            </div>
          {/if}
        </div>
        {#if row.source === 'local'}
          <div class='flex shrink-0 flex-col items-end justify-center gap-1'>
            {#if isFinished(row)}
              <Button size='xs' on:click={() => row.source === 'local' && play(row, row.episode + 1, 0)}>Next episode</Button>
              <Button size='xs' variant='secondary' on:click={() => row.source === 'local' && play(row, row.episode, 0)}>Play again</Button>
            {:else}
              <Button size='xs' on:click={() => row.source === 'local' && play(row, row.episode, row.currentTime)}>Resume</Button>
            {/if}
            <Button size='xs' variant='ghost' on:click={() => removeWatch(row.mediaId, row.episode)}>Remove</Button>
          </div>
        {/if}
      </div>
    {:else}
      <p class='py-10 text-center text-sm text-muted-foreground'>Nothing watched yet.</p>
    {/each}
  </div>
</div>
