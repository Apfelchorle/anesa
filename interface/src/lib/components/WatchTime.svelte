<script lang='ts'>
  import { onDestroy } from 'svelte'
  import { get, type Unsubscriber } from 'svelte/store'

  import { client, type Media } from '#lib/modules/anilist'
  import { estimateWatchTimeForMedia, formatWatchTime, isValidWatchTimeMinutes } from '#lib/modules/anilist/watch-time'
  import { settings } from '#lib/modules/settings'

  export let media: Media | undefined = undefined

  const viewerStore = client.client.viewer
  const userlistsStore = client.userlists

  let total: number | null = null

  const totalState: {
    key: string
    generation: number
    unsubscribe?: Unsubscriber
  } = {
    key: '',
    generation: 0
  }

  $: enabled = $settings.showWatchTime
  $: viewer = $viewerStore?.viewer
  $: viewerId = enabled ? viewer?.id ?? undefined : undefined
  // Only the Accounts card needs the AniList lifetime total. Media pages use
  // the already-loaded list collection for their estimate, so they never
  // issue a User request.
  $: totalKey = enabled && !media && viewerId ? `accounts:${viewerId}` : ''
  $: syncTotal(viewerId, totalKey)
  $: estimate = enabled && media && viewerId ? estimateWatchTimeForMedia($userlistsStore?.data, viewerId, media) : null

  function stopTotalSubscription () {
    totalState.generation += 1
    totalState.unsubscribe?.()
    totalState.unsubscribe = undefined
  }

  function seedTotal (viewerId: number): number | null {
    const viewer = get(viewerStore)?.viewer
    if (viewer?.id !== viewerId) return null
    const minutes = viewer.statistics?.anime?.minutesWatched
    return isValidWatchTimeMinutes(minutes) ? minutes : null
  }

  function syncTotal (viewerId: number | undefined, viewKey: string) {
    const key = viewerId && viewKey ? `${viewerId}:${viewKey}` : ''
    if (totalState.key === key) return

    stopTotalSubscription()
    totalState.key = key
    total = null
    if (!viewerId || !viewKey) return

    total = seedTotal(viewerId)
    const generation = totalState.generation
    const source = client.user(viewerId, false, 'cache-and-network')

    totalState.unsubscribe = source.subscribe(result => {
      if (totalState.key !== key || totalState.generation !== generation) return
      if (get(viewerStore)?.viewer?.id !== viewerId) return
      if (result.error) return

      const user = result.data?.User
      if (user?.id !== viewerId) return

      const minutes = user.statistics?.anime?.minutesWatched
      if (isValidWatchTimeMinutes(minutes)) {
        total = minutes
      } else if (!result.stale) {
        total = null
      }
    })
  }

  onDestroy(() => {
    stopTotalSubscription()
    totalState.key = ''
  })
</script>

{#if enabled && viewerId}
  {#if media}
    <div class='flex flex-wrap items-center justify-center md:justify-start gap-x-4 gap-y-1 text-xs md:text-sm text-muted-foreground'>
      <span class='inline-flex items-center gap-1.5 whitespace-nowrap'>
        <span>Estimated watch time</span>
        <span class='font-semibold text-foreground'>{formatWatchTime(estimate)}</span>
      </span>
    </div>
  {:else}
    <div class='flex flex-col text-left leading-tight'>
      <span class='text-[9px] text-muted-foreground'>AniList total</span>
      <span class='text-sm font-semibold text-foreground'>{formatWatchTime(total)}</span>
    </div>
  {/if}
{/if}
