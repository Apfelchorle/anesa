<script lang='ts'>
  import { SvelteFlowProvider } from '@xyflow/svelte'
  import { cubicInOut } from 'svelte/easing'
  import { prefersReducedMotion } from 'svelte/motion'
  import { get } from 'svelte/store'
  import { crossfade } from 'svelte/transition'

  import type { PageData } from './$types'

  import EpisodesList from '#lib/components/EpisodesList.svelte'
  import Recommendation from '#lib/components/ui/cards/recommendation.svelte'
  import { Threads } from '#lib/components/ui/forums'
  import { Relations } from '#lib/components/ui/relations'
  import * as Tabs from '#lib/components/ui/tabs'
  import { Themes } from '#lib/components/ui/themes'
  import '@xyflow/svelte/dist/style.css'
  import { dragScroll } from '#lib/modules/navigate'
  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  export let data: PageData

  $: anime = data.anime

  $: info = data.info

  $: media = $info.data?.Media ?? $anime.Media!

  let expanded = false

  $: mediaId = media.id

  $: eps = data.eps

  interface SectionTab {
    value: string
    label: string
    setting?: 'showRelationsTab' | 'showThreadsTab' | 'showThemesTab' | 'showRecommendationsTab'
  }

  const sectionTabs: SectionTab[] = [
    { value: 'episodes', label: 'Episodes' },
    { value: 'relations', label: 'Relations', setting: 'showRelationsTab' },
    { value: 'threads', label: 'Threads', setting: 'showThreadsTab' },
    { value: 'themes', label: 'Themes', setting: 'showThemesTab' },
    { value: 'recommendations', label: 'Recommendations', setting: 'showRecommendationsTab' }
  ]

  $: tabs = sectionTabs.filter(tab => !tab.setting || $settings[tab.setting])

  let value = 'episodes'

  $: if (!tabs.some(tab => tab.value === value)) value = tabs[0]?.value ?? 'episodes'

  const [send, receive] = crossfade({
    duration: () => (prefersReducedMotion.current || get(settings).legacyUI ? 0 : 220),
    easing: cubicInOut
  })
</script>

<Tabs.Root bind:value class='w-full' activateOnFocus={false} orientation='horizontal'>
  <div class='flex justify-start overflow-x-auto' use:dragScroll>
    <Tabs.List orientation='horizontal'>
      {#each tabs as tab (tab.value)}
        <Tabs.Trigger value={tab.value} id={`tab-${tab.value}`} aria-controls={`panel-${tab.value}`} aria-selected={value === tab.value} indicator class='px-8 data-[state=active]:text-contrast data-[state=active]:font-bold'>
          {#if value === tab.value}
            <span class='absolute inset-0 rounded-lg bg-custom' aria-hidden='true' in:send={{ key: 'anime-tab' }} out:receive={{ key: 'anime-tab' }} />
          {/if}
          <span class='relative z-[1]'>{tab.label}</span>
        </Tabs.Trigger>
      {/each}
    </Tabs.List>
  </div>
  <Tabs.Content value='episodes' id='panel-episodes' aria-labelledby='tab-episodes' tabindex={-1}>
    {#key value}
      <div class='tab-panel-in'>
        <EpisodesList {media} {eps} following={info} class='overflow-y-visible' />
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
  <Tabs.Content value='themes' id='panel-themes' aria-labelledby='tab-themes' tabindex={-1}>
    {#key value}
      <div class='tab-panel-in'>
        {#if value === 'themes'}
          {#key mediaId}
            <Themes {media} />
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
