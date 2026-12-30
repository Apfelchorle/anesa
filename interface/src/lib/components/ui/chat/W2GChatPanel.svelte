<script lang='ts'>
  import SendHorizontal from '@lucide/svelte/icons/send-horizontal'

  import Messages from './Messages.svelte'

  import { Button } from '#lib/components/ui/button'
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

<div class={cn(
  'flex flex-col justify-end overflow-clip flex-grow h-full min-h-0 w-96 max-w-full',
  modern ? 'liquid-dock p-4 border-l border-white/15' : 'px-4 pb-4'
)}>
  <div class='h-full overflow-y-scroll min-h-0 w-full flex flex-col-reverse'>
    {#if $w2globby}
      <Messages messages={$w2globby.messages} />
    {/if}
  </div>
  <div class={cn('flex gap-2', modern ? 'liquid-card rounded-2xl mt-3 p-2 items-end' : 'mt-4')} on:keydown|capture|stopPropagation={checkInput}>
    <Textarea
      bind:value={message}
      class={cn('h-auto px-3 w-full resize-none min-h-0 [field-sizing:content]', modern && 'border-0 bg-transparent shadow-none focus-visible:ring-0 py-2')}
      autocomplete='off'
      maxlength={256}
      aria-label='Chat message'
      placeholder={modern ? 'Write a message…' : 'Message'} />
    <Button on:click={sendMessage} size='icon' class={cn('mt-auto border-0 shrink-0', modern && (message.trim() ? 'liquid-lens rounded-full size-9' : 'liquid-pill rounded-full size-9 opacity-60'))} variant={modern ? 'ghost' : 'outline'} aria-label='Send message'>
      <SendHorizontal size={modern ? 16 : 18} />
    </Button>
  </div>
</div>
