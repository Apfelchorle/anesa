<script lang='ts'>
  import ChatProfile from './ChatProfile.svelte'

  import type { ChatUser } from '.'

  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  export let users: ChatUser[]

  $: processed = Object.entries(users)
  $: modern = $settings.tabDesigns.w2g === 'modern' && !$settings.legacyUI
</script>

<div class={cn('flex flex-col w-full max-w-full overflow-y-auto min-h-0 pb-2', modern ? 'gap-1.5' : 'md:w-72 px-5 md:max-h-full max-h-[40%]')}>
  <div class={modern ? 'space-y-1.5' : ''}>
    {#each processed as [key, user] (key)}
      <div class={cn('flex items-center', modern ? 'liquid-pill rounded-2xl px-2.5 py-2 gap-2.5' : 'pb-2')}>
        <ChatProfile {user} />
        <div class={cn('min-w-0 truncate', modern ? 'text-sm font-semibold' : 'text-md pl-2')}>
          {user.name}
        </div>
        {#if modern}
          <span class='ml-auto size-2 shrink-0 rounded-full bg-emerald-400 shadow-[0_0_8px_rgb(52_211_153_/_0.75)]' />
        {/if}
      </div>
    {/each}
  </div>
</div>
