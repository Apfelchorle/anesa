<script lang='ts'>
  import Heart from '@lucide/svelte/icons/heart'

  import { page } from '#lib/app-state'
  import SettingsNav from '#lib/components/SettingsNav.svelte'
  import SettingsSearch from '#lib/components/settings/SettingsSearch.svelte'
  import { Button } from '#lib/components/ui/button'
  import { Separator } from '#lib/components/ui/separator'
  import { activityState, idleState, lockedState } from '#lib/modules/idle'
  import native from '#lib/modules/native'
  import { dragScroll } from '#lib/modules/navigate'
  import SUPPORTS from '#lib/modules/settings/supports'
  import { cn, highEntropyValues } from '#lib/utils'
  import { version } from '$app/env'

  const items = [
    {
      title: 'Appearance',
      href: '/#/app/settings/appearance',
      aliases: ['/app/settings/interface']
    },
    {
      title: 'Playback',
      href: '/#/app/settings/playback',
      aliases: ['/app/settings/player']
    },
    {
      title: 'Subtitles',
      href: '/#/app/settings/subtitles'
    },
    {
      title: 'Torrents & Storage',
      href: '/#/app/settings/storage',
      aliases: ['/app/settings/client']
    },
    {
      title: 'Security',
      href: '/#/app/settings/security'
    },
    {
      title: 'Notifications',
      href: '/#/app/settings/notifications'
    },
    {
      title: 'Extensions',
      href: '/#/app/settings/extensions'
    },
    SUPPORTS.isMobile
      ? undefined
      : { title: 'Plugins', href: '/#/app/settings/plugins' },
    {
      title: 'Accounts',
      href: '/#/app/settings/accounts'
    },
    {
      title: 'App',
      href: '/#/app/settings/app'
    },
    {
      title: 'About',
      href: '/#/app/settings/about',
      aliases: ['/app/settings/changelog']
    }
  ].filter(e => !!e)

  let visibilityState: DocumentVisibilityState

  $: active = ($lockedState === 'locked' || visibilityState === 'hidden' || ($idleState === 'active' && $activityState === 'active'))

  $: current = $page.route.id === '/app/settings'
</script>

<svelte:document bind:visibilityState />

<div class='p-3 md:p-10 md:pb-0 pb-0 size-full flex flex-col'>
  <div class='flex justify-center'>
    <div class='space-y-0.5 lg:max-w-[1440px] w-full'>
      <h2 class='text-2xl font-bold'>Settings</h2>
      <p class='text-muted-foreground'>
        Manage your app settings, preferences and accounts.
      </p>
    </div>
  </div>
  <Separator class='my-3 md:my-6 max-w-[1440px] mx-auto' />
  <SettingsSearch />
  <div class='flex flex-col lg:flex-row gap-x-12 grow min-h-0 overflow-y-auto lg:justify-center pb-10 md:pb-0' use:dragScroll>
    <aside class={cn('lg:w-60 lg:shrink-0 flex flex-col sticky top-0 w-full md:bg-background z-20 h-full', !current && 'hidden md:flex')}>
      <div class='panel relative mb-4 flex shrink-0 flex-col gap-2 overflow-hidden rounded-2xl p-4 text-secondary'>
        <div class='relative font-bold text-foreground'>Support the Project</div>
        <div class='relative text-xs leading-relaxed text-muted-foreground'>Please consider supporting the upstream project by donating!</div>
        <Button on:click={() => native.openURL('https://github.com/sponsors/ThaUnknown/')} size='sm' variant='secondary' class='relative w-full shrink-0 whitespace-nowrap leading-none'>
          <Heart size={18} fill='currentColor' class={cn('shrink-0 text-[#fa68b6]', active && 'motion-safe:animate-[hearbeat_1s_ease-in-out_infinite_alternate]')} aria-hidden='true' />
          Donate
        </Button>
      </div>
      <SettingsNav {items} />
      <div class='mt-auto text-xs text-muted-foreground px-4 sm:px-2 py-3 md:py-5 flex flex-row lg:flex-col font-light gap-2 gap-x-4 flex-wrap'>
        <div>Interface v{version}</div>
        <div>Native {#await native.version() then version}{version}{:catch}Unknown{/await}</div>
        {#if highEntropyValues}
          {#await highEntropyValues then { architecture, platform, platformVersion }}
            <div>{platform} {platformVersion} {architecture}</div>
          {:catch e}
            <div>Could not obtain device version</div>
          {/await}
        {:else}
          <div>Could not obtain device version</div>
        {/if}
        <a href='/#/app/license' class='text-foreground underline'>License Information</a>
      </div>
    </aside>

    <div class='space-y-3 w-full pb-10 lg:max-w-6xl'>
      <slot />
      <!-- I give up, padding just will not work idk why -->
      <div class='h-4 hidden lg:block' />
    </div>
  </div>
</div>
