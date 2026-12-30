<script lang='ts' context='module'>
  import Check from '@lucide/svelte/icons/check'
  import DoorOpen from '@lucide/svelte/icons/door-open'
  import SendHorizontal from '@lucide/svelte/icons/send-horizontal'
  import UserPlus from '@lucide/svelte/icons/user-plus'

  import { Button } from '#lib/components/ui/button'
  import { Messages, UserList } from '#lib/components/ui/chat'
  import { Textarea } from '#lib/components/ui/textarea'
</script>

<script lang='ts'>
  import Copy from '@lucide/svelte/icons/copy'
  import MessageSquare from '@lucide/svelte/icons/message-square'
  import Users from '@lucide/svelte/icons/users'
  import { onDestroy } from 'svelte'
  import { toast } from 'svelte-sonner'

  import { TransitionButton } from '#lib/components/ui/button/extra'
  import Glass from '#lib/components/ui/liquid-glass/Glass.svelte'
  import GlassCard from '#lib/components/ui/liquid-glass/GlassCard.svelte'
  import { Separator } from '#lib/components/ui/separator'
  import native from '#lib/modules/native'
  import { settings } from '#lib/modules/settings'
  import { w2globby } from '#lib/modules/w2g/lobby'
  import { cn } from '#lib/utils'
  import { goto } from '$app/navigation'

  $: users = $w2globby!.peers
  $: messages = $w2globby!.messages
  $: modern = $settings.tabDesigns.w2g === 'modern' && !$settings.legacyUI

  let message = ''

  function sendMessage () {
    const trim = message.trim()
    if (trim) {
      $w2globby?.message(trim)
      message = ''
    }
  }

  async function checkInput (e: KeyboardEvent) {
    if (e.key === 'Enter' && !e.shiftKey) {
      sendMessage()
      e.preventDefault()
    }
  }

  $: processedUsers = Object.values($users).map(({ user }) => user)

  function quit () {
    goto('/#/app/home')
    $w2globby?.destroy()
  }
  function invite () {
    native.share({ title: 'Anesa W2G', text: 'Invite people to your Watch Together lobby', url: $w2globby?.inviteLink })
  }
  async function copyCode () {
    const code = $w2globby?.code
    if (!code) return
    try {
      await navigator.clipboard.writeText(code)
      toast.success('Copied lobby code')
    } catch {
      toast.info(`Lobby code: ${code}`)
    }
  }
  onDestroy(() => {
    if ($w2globby?.destroyed) $w2globby = undefined
  })
</script>

{#if modern}
  <div class='flex flex-col w-full relative h-full overflow-clip p-3 md:p-6 gap-4 min-h-0'>
    <Glass as='div' class='rounded-3xl p-4 sm:p-5 flex flex-wrap items-center justify-between gap-4 shrink-0'>
      <div class='min-w-0 space-y-1.5'>
        <div class='flex flex-wrap items-center gap-2.5'>
          <h2 class='text-2xl font-bold tracking-tight'>Watch Together</h2>
          <Glass
            as='button'
            type='button'
            material='tinted'
            class='bg-primary/20 inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-xs font-mono font-semibold hover:brightness-110 transition'
            on:click={copyCode}
            title='Copy lobby code'>
            <span class='size-1.5 rounded-full bg-emerald-400 animate-pulse' />
            {$w2globby?.code}
            <Copy size={12} class='opacity-75' />
          </Glass>
          <Glass as='span' class='inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-xs font-semibold text-foreground/85'>
            <Users size={12} class='text-primary' />
            {processedUsers.length} {processedUsers.length === 1 ? 'viewer' : 'viewers'}
          </Glass>
        </div>
        <p class='text-sm text-muted-foreground max-w-2xl'>
          Watch videos together with friends in real-time. Invite others to your lobby and chat while watching.
        </p>
      </div>
      <div class='flex items-center gap-2 shrink-0'>
        <TransitionButton on:click={invite} size='sm' class='rounded-full h-9 w-[6.25rem] px-4 gap-1.5 font-semibold' variant='outline' ariaLabel='Invite to Watch Together lobby'>
          <div slot='base' class='inline-flex items-center gap-1.5'>
            <UserPlus size={15} />
            Invite
          </div>
          <div slot='transition' class='inline-flex items-center gap-1.5'>
            <Check class='size-4 text-emerald-400' />
            Copied
          </div>
        </TransitionButton>
        <Button on:click={quit} size='sm' class='rounded-full h-9 px-4 gap-1.5 font-semibold' variant='outline' aria-label='Leave Watch Together lobby'>
          <DoorOpen size={15} />
          Leave
        </Button>
      </div>
    </Glass>

    <div class='flex md:flex-row flex-col-reverse grow min-h-0 gap-4'>
      <GlassCard class='rounded-3xl flex-grow h-full min-h-0' contentClass='flex flex-col justify-end overflow-clip p-4 h-full min-h-0'>
        {#if !$messages.length}
          <div class='m-auto flex flex-col items-center gap-2 text-center py-8 px-4'>
            <Glass as='div' class='grid size-12 place-items-center rounded-2xl text-primary'>
              <MessageSquare size={22} />
            </Glass>
            <div class='text-sm font-bold'>Say hello to your lobby</div>
            <div class='text-xs text-muted-foreground max-w-xs'>Share the lobby code above to invite friends. Messages sync peer-to-peer in real time.</div>
          </div>
        {:else}
          <div class='h-full overflow-y-scroll min-h-0 w-full flex flex-col-reverse pr-1'>
            <Messages {messages} />
          </div>
        {/if}
        <Glass as='div' class='mt-3 flex items-end gap-2 rounded-2xl p-2'>
          <Textarea
            bind:value={message}
            class='h-auto px-3 py-2 w-full resize-none min-h-0 border-0 bg-transparent shadow-none focus-visible:ring-0 [field-sizing:content]'
            autocomplete='off'
            maxlength={256}
            aria-label='Chat message'
            placeholder='Write a message…'
            on:keydown={checkInput} />
          <Button
            on:click={sendMessage}
            size='icon'
            disabled={!message.trim()}
            class={cn(
              'rounded-full size-9 shrink-0 transition-all',
              !message.trim() && 'opacity-60'
            )}
            variant={message.trim() ? 'default' : 'ghost'}
            aria-label='Send message'>
            <SendHorizontal size={16} />
          </Button>
        </Glass>
      </GlassCard>

      <GlassCard class='rounded-3xl w-full md:w-72 shrink-0 flex flex-col min-h-0 max-h-[38%] md:max-h-full' contentClass='p-4 flex flex-col min-h-0 h-full'>
        <div class='flex items-center justify-between pb-3 mb-2 border-b border-white/10'>
          <div class='text-xs font-bold uppercase tracking-wider text-muted-foreground flex items-center gap-1.5'>
            <Users size={13} class='text-primary' />
            In Lobby
          </div>
          <Glass as='span' material='tinted' class='bg-primary/20 rounded-full px-2 py-0.5 text-[10px] font-bold tabular-nums'>{processedUsers.length}</Glass>
        </div>
        <UserList users={processedUsers} />
      </GlassCard>
    </div>
  </div>
{:else}
  <div class='flex flex-col w-full relative h-full overflow-clip'>
    <div class='space-y-0.5 p-3 md:p-10 md:pb-0 pb-0'>
      <h2 class='text-2xl font-bold'>Watch Together <span class='text-muted-foreground text-lg ml-4 font-semibold'>{$w2globby?.code}</span></h2>
      <p class='text-muted-foreground'>
        Watch videos together with friends in real-time. You can invite others to your lobby and chat while watching.
      </p>
      <Separator class='!my-6' />
    </div>
    <div class='flex md:flex-row flex-col-reverse size-full min-h-0'>
      <div class='flex flex-col justify-end overflow-clip flex-grow px-4 pb-4 h-full min-h-0'>
        <div class='h-full overflow-y-scroll min-h-0 w-full flex flex-col-reverse'>
          <Messages {messages} />
        </div>
        <div class='flex mt-4 gap-2'>
          <Button on:click={quit} size='icon' class='border-0 shrink-0' variant='outline' aria-label='Leave Watch Together lobby'>
            <DoorOpen size={18} />
          </Button>
          <TransitionButton on:click={invite} size='icon' class='border-0 shrink-0' variant='outline' ariaLabel='Invite to Watch Together lobby'>
            <div slot='base'>
              <UserPlus size={18} />
            </div>
            <div slot='transition'>
              <Check class='size-4' />
            </div>
          </TransitionButton>
          <Textarea
            bind:value={message}
            class='h-auto px-3 w-full resize-none min-h-0 [field-sizing:content]'
            autocomplete='off'
            maxlength={256}
            aria-label='Chat message'
            placeholder='Message' on:keydown={checkInput} />
          <Button on:click={sendMessage} size='icon' class='border-0 shrink-0' variant='outline' aria-label='Send message'>
            <SendHorizontal size={18} />
          </Button>
        </div>
      </div>
      <UserList users={processedUsers} />
    </div>
  </div>
{/if}
