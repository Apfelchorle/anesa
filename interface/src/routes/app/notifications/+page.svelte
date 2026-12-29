<script lang='ts'>
  import CheckCheck from '@lucide/svelte/icons/check-check'
  import Inbox from '@lucide/svelte/icons/inbox'
  import Trash2 from '@lucide/svelte/icons/trash-2'

  import { Button } from '#lib/components/ui/button'
  import { Load } from '#lib/components/ui/img'
  import { notifications, unreadNotifications, markNotificationRead, markAllNotificationsRead, clearNotifications } from '#lib/modules/notifications'
  import { since } from '#lib/utils'
  import { goto } from '$app/navigation'

  function openNotification (id: string, mediaId: number) {
    markNotificationRead(id)
    goto(`/#/app/anime/${mediaId}`)
  }
</script>

<div class='h-full min-w-0 grow overflow-y-auto p-4 md:p-10'>
  <div class='mx-auto flex w-full max-w-2xl flex-col gap-4'>
    <div class='space-y-1'>
      <h1 class='flex items-center gap-2 text-2xl font-bold'>
        Release Notifications
        {#if $unreadNotifications}
          <span class='rounded-full bg-primary px-2 py-0.5 text-xs font-semibold text-primary-foreground'>{$unreadNotifications} new</span>
        {/if}
      </h1>
      <p class='text-sm text-muted-foreground'>New episodes from series on your AniList list that have aired but are still unwatched.</p>
    </div>

    <div class='flex justify-between'>
      <Button variant='ghost' size='sm' disabled={!$unreadNotifications} on:click={() => markAllNotificationsRead()}>
        <CheckCheck class='mr-1 size-4' />
        Mark all read
      </Button>
      <Button variant='ghost' size='sm' disabled={!$notifications.length} on:click={() => clearNotifications()}>
        <Trash2 class='mr-1 size-4' />
        Clear
      </Button>
    </div>

    {#if $notifications.length}
      <div class='flex flex-col gap-1'>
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
  </div>
</div>
