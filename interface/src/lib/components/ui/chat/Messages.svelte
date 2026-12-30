<script lang='ts'>
  import ChatProfile from './ChatProfile.svelte'

  import type { ChatMessage } from '.'
  import type { Writable } from 'simple-store-svelte'

  import Glass from '#lib/components/ui/liquid-glass/Glass.svelte'
  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  export let messages: Writable<ChatMessage[]>
  $: modern = $settings.tabDesigns.w2g === 'modern' && !$settings.legacyUI

  function groupMessages (messages: ChatMessage[]) {
    if (!messages.length) return []
    const grouped = []
    for (const { message, user, type, date } of messages) {
      const last = grouped[grouped.length - 1]!
      if (grouped.length && last.user.id === user.id) {
        last._messages.push(message)
      } else {
        grouped.push({ user, _messages: [message], type, date })
      }
    }
    return grouped
  }
</script>

{#each groupMessages($messages).toReversed() as { type, user, date, _messages }, i (i)}
  {@const incoming = type === 'incoming'}
  <div class='flex flex-row mt-3' class:flex-row={incoming} class:flex-row-reverse={!incoming}>
    <ChatProfile {user} />
    <div class='flex flex-col px-2 items-start flex-auto' class:items-start={incoming} class:items-end={!incoming}>
      <div class='pb-1 flex flex-row items-center px-1'>
        <div class='font-bold text-sm'>
          {user.name}
        </div>
        <div class='text-muted-foreground pl-2 text-[10px] leading-relaxed'>
          {date.toLocaleTimeString()}
        </div>
      </div>
      {#each _messages as message, i (i)}
        {#if modern}
          <Glass
            as='div'
            material={incoming ? 'clear' : 'tinted'}
            surface={incoming ? 'frosted' : 'liquid'}
            class={cn(
              'py-2 px-3.5 mb-1 select-all text-xs whitespace-pre-wrap max-w-[calc(100%-88px)] rounded-2xl',
              incoming ? 'rounded-tl-md' : 'bg-primary text-primary-foreground rounded-tr-md'
            )}>
            {message}
          </Glass>
        {:else}
          <div class={cn(
            'py-2 px-3.5 mb-1 select-all text-xs whitespace-pre-wrap max-w-[calc(100%-88px)] bg-muted rounded-t-xl',
            !incoming && '!bg-theme',
            incoming ? 'rounded-r-xl' : 'rounded-l-xl'
          )}>
            {message}
          </div>
        {/if}
      {/each}
    </div>
  </div>
{/each}
