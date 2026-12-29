<script lang='ts'>
  import { SvelteFlowProvider } from '@xyflow/svelte'
  import { cubicInOut } from 'svelte/easing'
  import { prefersReducedMotion } from 'svelte/motion'
  import { get } from 'svelte/store'
  import { crossfade } from 'svelte/transition'

  import type { PageData } from './$types'

  import Recommendation from '#lib/components/ui/cards/recommendation.svelte'
  import { Threads } from '#lib/components/ui/forums'
  import { Relations } from '#lib/components/ui/relations'
  import * as Tabs from '#lib/components/ui/tabs'
  import '@xyflow/svelte/dist/style.css'
  import { desc, format, status } from '#lib/modules/anilist'
  import { dragScroll } from '#lib/modules/navigate'
  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  export let data: PageData

  $: manga = data.manga
  $: info = data.info
  $: media = $info.data?.Media ?? $manga.Media!

  let expanded = false

  $: mediaId = media.id

  interface SectionTab {
    value: string
    label: string
    setting?: 'showRelationsTab' | 'showThreadsTab' | 'showRecommendationsTab'
  }

  const sectionTabs: SectionTab[] = [
    { value: 'details', label: 'Details' },
    { value: 'relations', label: 'Relations', setting: 'showRelationsTab' },
    { value: 'threads', label: 'Threads', setting: 'showThreadsTab' },
    { value: 'recommendations', label: 'Recommendations', setting: 'showRecommendationsTab' }
  ]

  $: tabs = sectionTabs.filter(tab => !tab.setting || $settings[tab.setting])

  let value = 'details'

  $: if (!tabs.some(tab => tab.value === value)) value = tabs[0]?.value ?? 'details'

  const [send, receive] = crossfade({
    duration: () => (prefersReducedMotion.current || get(settings).legacyUI ? 0 : 220),
    easing: cubicInOut
  })

  const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec']

  function dateLabel (date?: { year?: number | null, month?: number | null, day?: number | null } | null) {
    if (!date?.year) return 'Unknown'
    const parts = [date.month ? MONTHS[date.month - 1] : undefined, date.day, date.year].filter(Boolean)
    return parts.join(' ')
  }

  function sourceLabel (source?: string | null) {
    if (!source) return 'Unknown'
    return source.toLowerCase().replaceAll('_', ' ').replace(/\b\w/g, letter => letter.toUpperCase())
  }

  $: startDate = dateLabel(media.startDate)
  $: endDate = dateLabel(media.endDate)
  $: published = media.startDate?.year
    ? `${startDate}${media.endDate?.year ? ` – ${endDate}` : ' – Present'}`
    : 'Unknown'

  const stats = [
    { label: 'Chapters', key: 'chapters' },
    { label: 'Volumes', key: 'volumes' },
    { label: 'Status', key: 'status' },
    { label: 'Format', key: 'format' },
    { label: 'Published', key: 'published' },
    { label: 'Source', key: 'source' }
  ]
</script>

<Tabs.Root bind:value class='w-full' activateOnFocus={false} orientation='horizontal'>
  <div class='flex justify-start overflow-x-auto' use:dragScroll>
    <Tabs.List orientation='horizontal'>
      {#each tabs as tab (tab.value)}
        <Tabs.Trigger value={tab.value} id={`tab-${tab.value}`} aria-controls={`panel-${tab.value}`} aria-selected={value === tab.value} indicator class='px-8 data-[state=active]:text-contrast data-[state=active]:font-bold'>
          {#if value === tab.value}
            <span class='absolute inset-0 rounded-lg bg-custom' aria-hidden='true' in:send={{ key: 'manga-tab' }} out:receive={{ key: 'manga-tab' }} />
          {/if}
          <span class='relative z-[1]'>{tab.label}</span>
        </Tabs.Trigger>
      {/each}
    </Tabs.List>
  </div>
  <Tabs.Content value='details' id='panel-details' aria-labelledby='tab-details' tabindex={-1}>
    {#key value}
      <div class='tab-panel-in'>
        {#if value === 'details'}
          <div class='pt-3 flex flex-col gap-4'>
            <div class='grid gap-3 grid-cols-2 md:grid-cols-3 lg:grid-cols-6'>
              {#each stats as stat (stat.key)}
                <div class='panel px-4 py-3 transition-colors duration-200 hover:border-primary/20'>
                  <div class='text-[11px] uppercase tracking-wide text-muted-foreground font-bold'>{stat.label}</div>
                  <div class='text-base font-bold mt-1 capitalize'>
                    {#if stat.key === 'chapters'}
                      {media.chapters ?? 'Unknown'}
                    {:else if stat.key === 'volumes'}
                      {media.volumes ?? 'Unknown'}
                    {:else if stat.key === 'status'}
                      {status(media)}
                    {:else if stat.key === 'format'}
                      {format(media)}
                    {:else if stat.key === 'published'}
                      {published}
                    {:else}
                      {sourceLabel(media.source)}
                    {/if}
                  </div>
                </div>
              {/each}
            </div>
            <div class='panel px-5 py-4'>
              <h2 class='font-bold text-lg mb-2'>Synopsis</h2>
              <p class='whitespace-pre-wrap text-sm leading-relaxed text-muted-foreground'>{desc(media)}</p>
            </div>
            {#if media.synonyms?.length}
              <div class='panel px-5 py-4'>
                <h2 class='font-bold text-lg mb-2'>Alternative Titles</h2>
                <div class='flex flex-wrap gap-2'>
                  {#each media.synonyms as synonym (synonym)}
                    <span class='rounded-md bg-secondary px-2.5 py-1 text-xs font-medium text-muted-foreground'>{synonym}</span>
                  {/each}
                </div>
              </div>
            {/if}
          </div>
        {/if}
      </div>
    {/key}
  </Tabs.Content>
  <Tabs.Content value='relations' id='panel-relations' aria-labelledby='tab-relations' tabindex={-1}>
    {#key value}
      <div class='tab-panel-in'>
        {#if value === 'relations'}
          <div class={cn('border border-border rounded overflow-clip mt-3 transition-[height]', expanded ? 'h-[80vh]' : 'h-72')}>
            <SvelteFlowProvider>
              <Relations {media} bind:expanded />
            </SvelteFlowProvider>
          </div>
        {/if}
      </div>
    {/key}
  </Tabs.Content>
  <Tabs.Content value='threads' id='panel-threads' aria-labelledby='tab-threads' tabindex={-1}>
    {#key value}
      <div class='tab-panel-in'>
        {#if value === 'threads'}
          {#key mediaId}
            <Threads {media} initial={info} />
          {/key}
        {/if}
      </div>
    {/key}
  </Tabs.Content>
  <Tabs.Content value='recommendations' id='panel-recommendations' aria-labelledby='tab-recommendations' tabindex={-1}>
    {#key value}
      <div class='tab-panel-in'>
        {#if value === 'recommendations'}
          {#key mediaId}
            <div class='pointer-events-auto grid justify-center grid-cols-[repeat(auto-fill,minmax(184px,max-content))]'>
              <Recommendation query={info} />
            </div>
          {/key}
        {/if}
      </div>
    {/key}
  </Tabs.Content>
</Tabs.Root>
