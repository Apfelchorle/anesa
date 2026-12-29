<script lang='ts'>
  import Bell from '@lucide/svelte/icons/bell'
  import BellDot from '@lucide/svelte/icons/bell-dot'
  import CheckCheck from '@lucide/svelte/icons/check-check'
  import Inbox from '@lucide/svelte/icons/inbox'
  import Trash2 from '@lucide/svelte/icons/trash-2'

  import { Button } from '../button'
  import * as Dialog from '../dialog'
  import { Load } from '../img'

  import SidebarButton from './SidebarButton.svelte'

  import { notifications, unreadNotifications, markNotificationRead, markAllNotificationsRead, clearNotifications } from '#lib/modules/notifications'
  import { since } from '#lib/utils'
  import { goto } from '$app/navigation'

  export let size: 'default' | 'icon-lg' = 'default'

  let open = false

  function openNotification (id: string, mediaId: number) {
    markNotificationRead(id)
    // Navigating replaces the dialog history state; setting open=false here
    // would race history.back() in Dialog.Root against the navigation.
    goto(`/#/app/anime/${mediaId}`)
  }
</script>

<Dialog.Root portal='#root' bind:open>
  <Dialog.Trigger asChild let:builder>
    <SidebarButton builders={[builder]} {size} label='Alerts' class='animated-icon' aria-label='Release notifications'>
      {#if $unreadNotifications}
        <span class='relative'>
          <BellDot size={18} />
          <span class='absolute -top-2 -right-2.5 flex size-4 items-center justify-center rounded-full bg-red-500 text-[0.6rem] font-bold leading-none text-white'>
            {$unreadNotifications > 9 ? '9+' : $unreadNotifications}
          </span>
        </span>
      {:else}
        <Bell size={18} />
      {/if}
    </SidebarButton>
  </Dialog.Trigger>
  <Dialog.Content class='flex max-h-[80vh] w-[min(28rem,calc(100vw-2rem))] flex-col gap-3 bg-background'>
    <Dialog.Header>
      <Dialog.Title class='flex items-center gap-2 text-xl font-bold'>
        Release Notifications
        {#if $unreadNotifications}
          <span class='rounded-full bg-primary px-2 py-0.5 text-xs font-semibold text-primary-foreground'>{$unreadNotifications} new</span>
        {/if}
      </Dialog.Title>
      <Dialog.Description>
        New episodes from series on your AniList list that have aired but are still unwatched.
      </Dialog.Description>
    </Dialog.Header>

    {#if $notifications.length}
      <div class='-mx-1 flex min-h-0 flex-col gap-1 overflow-y-auto px-1'>
        {#each $notifications as notification (notification.id)}
          <button
            type='button'
            class='hover:bg-foreground/8 focus-visible:bg-foreground/8 flex w-full gap-3 rounded-xl p-2 text-left transition-colors focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring/60'
            class:opacity-60={notification.readAt}
            on:click={() => openNotification(notification.id, notification.mediaId)}
          >
            <Load src={notification.image} alt='' class='h-16 w-12 shrink-0 rounded object-cover' />
            <span class='flex min-w-0 flex-col justify-center gap-0.5'>
              <span class='line-clamp-2 text-sm font-semibold'>{notification.title}</span>
              <span class='text-muted-foreground text-xs'>Episode {notification.episode} aired {since(new Date(notification.airedAt))}</span>
              {#if !notification.readAt}
                <span class='text-primary text-xs font-semibold'>New</span>
              {/if}
            </span>
          </button>
        {/each}
      </div>
    {:else}
      <div class='text-muted-foreground flex flex-col items-center justify-center gap-2 py-10'>
        <Inbox size={32} />
        <span class='text-sm'>You are all caught up.</span>
      </div>
    {/if}

    <Dialog.Footer class='flex-row justify-between'>
      <Button variant='ghost' size='sm' disabled={!$unreadNotifications} on:click={() => markAllNotificationsRead()}>
        <CheckCheck class='mr-1 size-4' />
        Mark all read
      </Button>
      <Button variant='ghost' size='sm' disabled={!$notifications.length} on:click={() => clearNotifications()}>
        <Trash2 class='mr-1 size-4' />
        Clear
      </Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
