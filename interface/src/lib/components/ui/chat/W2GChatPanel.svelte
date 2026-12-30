<script lang='ts'>
  import SendHorizontal from '@lucide/svelte/icons/send-horizontal'

  import Messages from './Messages.svelte'

  import { Button } from '#lib/components/ui/button'
  import Glass from '#lib/components/ui/liquid-glass/Glass.svelte'
  import GlassCard from '#lib/components/ui/liquid-glass/GlassCard.svelte'
  import { Textarea } from '#lib/components/ui/textarea'
  import { navigate } from '#lib/modules/navigate'
  import { settings } from '#lib/modules/settings'
  import { w2globby } from '#lib/modules/w2g/lobby'
  import { cn } from '#lib/utils'

  let message = ''
  $: modern = $settings.tabDesigns.w2g === 'modern' && !$settings.legacyUI

  function sendMessage () {
    const trimmed = message.trim()
    if (!trimmed) return
    $w2globby?.message(trimmed)
    message = ''
  }

  function checkInput (e: KeyboardEvent) {
    if (e.key === 'Enter' && !e.shiftKey && message.trim()) {
      sendMessage()
      e.preventDefault()
    }
    navigate(e)
  }
</script>

{#if modern}
  <Glass as='div' class='flex flex-col justify-end overflow-clip flex-grow h-full min-h-0 w-96 max-w-full rounded-3xl p-4'>
    <div class='h-full overflow-y-scroll min-h-0 w-full flex flex-col-reverse'>
      {#if $w2globby}
        <Messages messages={$w2globby.messages} />
      {/if}
    </div>
    <GlassCard class='rounded-2xl mt-3' contentClass='flex gap-2 p-2 items-end'>
      <div class='flex gap-2 w-full items-end' on:keydown|capture|stopPropagation={checkInput}>
        <Textarea
          bind:value={message}
          class='h-auto px-3 w-full resize-none min-h-0 border-0 bg-transparent shadow-none focus-visible:ring-0 py-2'
          autocomplete='off'
          maxlength={256}
          aria-label='Chat message'
          placeholder='Write a message…' />
        <Button
          on:click={sendMessage}
          size='icon'
          variant={message.trim() ? 'default' : 'ghost'}
          class={cn('mt-auto shrink-0 rounded-full size-9', !message.trim() && 'opacity-60')}
          aria-label='Send message'>
          <SendHorizontal size={16} />
        </Button>
      </div>
    </GlassCard>
  </Glass>
{:else}
  <div class='flex flex-col justify-end overflow-clip flex-grow h-full min-h-0 w-96 max-w-full px-4 pb-4'>
    <div class='h-full overflow-y-scroll min-h-0 w-full flex flex-col-reverse'>
      {#if $w2globby}
        <Messages messages={$w2globby.messages} />
      {/if}
    </div>
    <div class='flex gap-2 mt-4' on:keydown|capture|stopPropagation={checkInput}>
      <Textarea
        bind:value={message}
        class='h-auto px-3 w-full resize-none min-h-0 [field-sizing:content]'
        autocomplete='off'
        maxlength={256}
        aria-label='Chat message'
        placeholder='Message' />
      <Button on:click={sendMessage} size='icon' class='mt-auto border-0 shrink-0' variant='outline' aria-label='Send message'>
        <SendHorizontal size={18} />
      </Button>
    </div>
  </div>
{/if}
