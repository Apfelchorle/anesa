<script lang='ts'>
  import { PencilLine } from './icons/animated'

  import { Button } from '#lib/components/ui/button'
  import * as Dialog from '#lib/components/ui/dialog'
  import { Load } from '#lib/components/ui/img'
  import { Input } from '#lib/components/ui/input'
  import * as Select from '#lib/components/ui/select'
  import { banner, cover, title, type Media } from '#lib/modules/anilist'
  import { list, progress as _progress, progressVolumes as _progressVolumes, score as _score, repeat as _repeat, authAggregator, lists } from '#lib/modules/auth'
  import { dragScroll } from '#lib/modules/navigate'
  import { breakpoints, cn } from '#lib/utils'

  export let media: Media

  const ANIME_STATUS_LABELS = {
    CURRENT: 'Watching',
    PLANNING: 'Plan to Watch',
    COMPLETED: 'Completed',
    PAUSED: 'Paused',
    DROPPED: 'Dropped',
    REPEATING: 'Re-Watching'
  }

  const MANGA_STATUS_LABELS = {
    CURRENT: 'Reading',
    PLANNING: 'Plan to Read',
    COMPLETED: 'Completed',
    PAUSED: 'Paused',
    DROPPED: 'Dropped',
    REPEATING: 'Re-Reading'
  }

  const isManga = media.type === 'MANGA'
  const statusLabels = isManga ? MANGA_STATUS_LABELS : ANIME_STATUS_LABELS

  const listStore = list(media)
  const listsStore = lists(media)
  const scoreStore = _score(media)
  const progressStore = _progress(media)
  const progressVolumesStore = _progressVolumes(media)
  const repeatStore = _repeat(media)

  let status = { value: $listStore ?? 'CURRENT', label: statusLabels[$listStore ?? 'CURRENT'] }
  let score = { value: Number($scoreStore ?? 0), label: '' + ($scoreStore ?? 0) }

  let progress = $progressStore ?? 0
  let progressVolumes = $progressVolumesStore ?? 0
  let repeat = $repeatStore ?? 0

  function deleteEntry () {
    authAggregator.delete(media)
  }

  function saveEntry () {
    authAggregator.entry({
      id: media.id,
      score: Number(score.value) * 10,
      repeat: Number(repeat),
      progress: Number(progress),
      progressVolumes: isManga ? Number(progressVolumes) : undefined,
      status: status.value,
      lists: $listsStore?.filter(({ enabled }) => enabled).map(({ name }) => name)
    }, isManga ? 'MANGA' : 'ANIME')
  }
</script>

<Dialog.Root portal='#root'>
  <Dialog.Trigger let:builder asChild>
    <Button size='icon' class={cn('bg-custom-400 shrink-0 text-contrast animated-icon', isManga ? 'rounded-md' : 'rounded-l-none')} aria-label='Edit list entry' builders={[builder]}>
      <PencilLine class='size-4' />
    </Button>
  </Dialog.Trigger>
  <Dialog.Content class='flex justify-center max-h-[80%] max-w-3xl p-0'>
    <div class='flex flex-col sm:flex-row w-full overflow-y-auto' use:dragScroll>
      <div class='relative w-full h-[150px] sm:w-[260px] sm:h-[400px] shrink-0'>
        <Load alt='images' color={media.coverImage?.color} class='object-cover size-full sm:rounded-l-lg overflow-clip' src={$breakpoints.sm ? cover(media) : banner(media)} />
      </div>
      <form class='flex flex-col w-full rounded-r-lg h-full'>
        <div class='pt-4 px-5 w-full'>
          <h3 class='text-xl leading-6 font-semibold z-30 text-foreground sm:line-clamp-1 line-clamp-2'>{title(media)}</h3>
        </div>
        <div class='px-5 py-3 grid grid-cols-1 sm:grid-cols-2 gap-5 w-full'>
          <div class='mt-1 flex flex-col'>
            <div class='font-bold text-muted-foreground text-sm mb-2'>Status</div>
            <Select.Root bind:selected={status}>
              <Select.Trigger>
                <Select.Value placeholder='Status' />
              </Select.Trigger>
              <Select.Content sameWidth={true}>
                <Select.Item value='CURRENT'>{statusLabels.CURRENT}</Select.Item>
                <Select.Item value='PLANNING'>{statusLabels.PLANNING}</Select.Item>
                <Select.Item value='COMPLETED'>{statusLabels.COMPLETED}</Select.Item>
                <Select.Item value='PAUSED'>{statusLabels.PAUSED}</Select.Item>
                <Select.Item value='DROPPED'>{statusLabels.DROPPED}</Select.Item>
                <Select.Item value='REPEATING'>{statusLabels.REPEATING}</Select.Item>
              </Select.Content>
            </Select.Root>
          </div>
          <div class='mt-1 flex flex-col'>
            <div class='font-bold text-muted-foreground text-sm mb-2'>Score</div>
            <Select.Root bind:selected={score}>
              <Select.Trigger>
                <Select.Value placeholder='Score' />
              </Select.Trigger>
              <Select.Content sameWidth={true}>
                <Select.Item value='0' />
                <Select.Item value='1' />
                <Select.Item value='2' />
                <Select.Item value='3' />
                <Select.Item value='4' />
                <Select.Item value='5' />
                <Select.Item value='6' />
                <Select.Item value='7' />
                <Select.Item value='8' />
                <Select.Item value='9' />
                <Select.Item value='10' />
              </Select.Content>
            </Select.Root>
          </div>
          <div class='mt-1 flex flex-col'>
            <div class='font-bold text-muted-foreground text-sm mb-2'>{isManga ? 'Chapters' : 'Progress'}</div>
            <Input type='number' inputmode='numeric' pattern='[0-9]*.?[0-9]*' min='0' max={isManga ? (media.chapters ?? 'Infinity') : 'Infinity'} bind:value={progress} />
          </div>
          {#if isManga}
            <div class='mt-1 flex flex-col'>
              <div class='font-bold text-muted-foreground text-sm mb-2'>Volumes</div>
              <Input type='number' inputmode='numeric' pattern='[0-9]*.?[0-9]*' min='0' max={media.volumes ?? 'Infinity'} bind:value={progressVolumes} />
            </div>
          {/if}
          <div class='mt-1 flex flex-col'>
            <div class='font-bold text-muted-foreground text-sm mb-2'>{isManga ? 'Re-read Times' : 'Rewatched Times'}</div>
            <Input type='number' inputmode='numeric' pattern='[0-9]*.?[0-9]*' min='0' max='Infinity' bind:value={repeat} />
          </div>
        </div>
        <div class='px-4 py-3 gap-3 mt-auto flex flex-col sm:flex-row-reverse sm:px-6'>
          <Dialog.Close let:builder asChild>
            <Button on:click={saveEntry} builders={[builder]}>Save Changes</Button>
            <Button variant='secondary' builders={[builder]}>Cancel</Button>
            <Button variant='destructive' on:click={deleteEntry} builders={[builder]}>Delete</Button>
          </Dialog.Close>
        </div>
      </form>
    </div>
  </Dialog.Content>
</Dialog.Root>
