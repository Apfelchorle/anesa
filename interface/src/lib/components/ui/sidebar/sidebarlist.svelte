<script lang='ts'>
  import BookOpen from '@lucide/svelte/icons/book-open'
  import Heart from '@lucide/svelte/icons/heart'
  import Play from '@lucide/svelte/icons/play'

  import { BannerImage } from '../banner'
  import { Button } from '../button'

  import NotificationCenter from './NotificationCenter.svelte'
  import SidebarButton from './SidebarButton.svelte'

  import { page } from '#lib/app-state'
  import StatusDot from '#lib/components/StatusDot.svelte'
  import Logo from '#lib/components/icons/Logo.svelte'
  import { Home, Search, Calendar, Users, Download, Bolt, LogIn, Messages } from '#lib/components/icons/animated'
  import * as Avatar from '#lib/components/ui/avatar'
  import client from '#lib/modules/auth/client'
  import { lockedState, idleState, activityState } from '#lib/modules/idle'
  import { irc } from '#lib/modules/irc/lobby'
  import native from '#lib/modules/native'
  import SUPPORTS from '#lib/modules/settings/supports'
  import { w2globby } from '#lib/modules/w2g/lobby'
  import { breakpoints, cn, highEntropyValues } from '#lib/utils'
  import { goto } from '$app/navigation'

  let visibilityState: DocumentVisibilityState

  $: active = ($lockedState === 'locked' || visibilityState === 'hidden' || ($idleState === 'active' && $activityState === 'active')) && $page.route.id !== '/app/player' && !SUPPORTS.isUnderPowered

  let isMac = false

  if (highEntropyValues) highEntropyValues.then(({ platform }) => { isMac = platform === 'macOS' })

  const viewer = client.viewer

  function onLogoKeydown (e: Event) {
    const key = (e as KeyboardEvent).key
    if (key !== 'Enter' && key !== ' ') return
    e.preventDefault()
    goto('/#/app/home')
  }

  let size: 'default' | 'icon-lg' = 'default'

  $: size = ($breakpoints.md ? 'default' : 'icon-lg')
</script>

<svelte:document bind:visibilityState />

<BannerImage class='absolute top-0 left-0 w-14 -z-10 hidden md:block' />
<Logo class={cn('mb-1 h-10 object-contain px-2.5 hidden md:block text-foreground ml-2 cursor-pointer', isMac && 'mt-3')} role='button' tabindex='0' aria-label='Home' on:keydown={onLogoKeydown} on:click={() => goto('/#/app/home')} />
{#if SUPPORTS.isAndroidTV}
  <SidebarButton href='/#/app/player' class='hidden md:flex py-0' aria-label='Player'>
    <Play size={16} />
  </SidebarButton>
{/if}
<SidebarButton href='/#/app/home' class='animated-icon' {size} label='Home' aria-label='Home'>
  <Home size={18} />
</SidebarButton>
<SidebarButton href='/#/app/search' class='animated-icon' {size} label='Search' aria-label='Search'>
  <Search size={18} />
</SidebarButton>
<SidebarButton href='/#/app/manga' class='animated-icon' {size} label='Manga' aria-label='Manga'>
  <BookOpen size={18} />
</SidebarButton>
<SidebarButton href='/#/app/schedule' class='animated-icon' {size} label='Schedule' aria-label='Schedule'>
  <Calendar size={18} />
</SidebarButton>
<SidebarButton href='/#/app/w2g' class='animated-icon' {size} label='Together' aria-label='Watch Together'>
  <span class='relative'>
    <Users size={18} />
    {#if $w2globby}
      <StatusDot class='-top-1 -right-1.5 absolute !me-0' variant='COMPLETED' />
    {/if}
  </span>
</SidebarButton>
<SidebarButton href='/#/app/chat' class='animated-icon' {size} label='Chat' aria-label='Global Chat'>
  <span class='relative'>
    <Messages size={18} />
    {#if $irc}
      <StatusDot class='-top-1 -right-1.5 absolute !me-0' variant='COMPLETED' />
    {/if}
  </span>
</SidebarButton>
<SidebarButton href='/#/app/client' class='animated-icon' {size} label='Client' aria-label='Client'>
  <Download size={18} />
</SidebarButton>
<NotificationCenter {size} />
<Button variant='ghost' {size} aria-label='Support the project' on:click={() => native.openURL('https://github.com/sponsors/ThaUnknown/')} class='px-2 w-full md:pl-4 md:w-12 md:rounded-l-none relative mt-auto hover:text-[#fa68b6] text-[#fa68b6]'>
  <Heart size={18} fill='currentColor' class={cn('drop-shadow-[0_0_0.55rem_#fa68b6aa]', active && 'animate-[hearbeat_1s_ease-in-out_infinite_alternate]')} />
</Button>
<SidebarButton href='/#/app/settings' class='animated-icon !transition-none' {size} label='Settings' aria-label='Settings'>
  <Bolt size={18} />
</SidebarButton>
<SidebarButton href='/#/app/profile' class='hidden md:flex animated-icon' {size} aria-label={$viewer ? 'Profile' : 'Sign in'}>
  <!-- <SidebarButton href='/#/app/profile' class='hidden md:flex py-0 animated-icon'> -->
  {#if $viewer}
    <Avatar.Root class='size-6 rounded-md'>
      <Avatar.Image src={$viewer.avatar?.large ?? ''} alt={$viewer.name} />
      <Avatar.Fallback>{$viewer.name}</Avatar.Fallback>
    </Avatar.Root>
  {:else}
    <LogIn size={18} />
  {/if}
</SidebarButton>
