<script lang='ts'>
  import ExternalLink from '@lucide/svelte/icons/external-link'
  import Heart from '@lucide/svelte/icons/heart'
  import ScrollText from '@lucide/svelte/icons/scroll-text'
  import ShieldCheck from '@lucide/svelte/icons/shield-check'

  import SettingCard from '#lib/components/SettingCard.svelte'
  import Logo from '#lib/components/icons/Logo.svelte'
  import { Button } from '#lib/components/ui/button'
  import native from '#lib/modules/native'
  import { highEntropyValues } from '#lib/utils'
  import { version } from '$app/env'
</script>

<div class='space-y-2'>
  <h3 class='text-xl font-bold'>About</h3>
  <p class='text-sm text-muted-foreground'>Version information, changelog and licenses for Anesa.</p>
</div>

<div class='panel flex flex-wrap items-center gap-4 p-5 md:p-6'>
  <div class='grid size-16 shrink-0 place-items-center rounded-2xl border border-foreground/10 bg-muted'>
    <Logo class='size-9 text-primary' />
  </div>
  <div class='min-w-0 flex-1'>
    <div class='text-2xl font-black tracking-tight'>Anesa</div>
    <div class='text-sm text-muted-foreground'>Anime streaming, torrenting and watching together.</div>
  </div>
  <div class='flex flex-wrap gap-2'>
    <Button href='/#/app/settings/changelog' variant='secondary' class='gap-2'>
      <ScrollText size={15} aria-hidden='true' />
      Changelog
    </Button>
    <Button href='/#/app/license' variant='secondary' class='gap-2'>
      <ShieldCheck size={15} aria-hidden='true' />
      License
    </Button>
    <Button variant='secondary' class='gap-2' on:click={() => native.openURL('https://github.com/sponsors/ThaUnknown/')}>
      <Heart size={15} class='text-pink-400' fill='currentColor' aria-hidden='true' />
      Sponsor
    </Button>
  </div>
</div>

<SettingCard class='md:flex-col md:items-start' title='Build Information' description='Versions reported by the interface and the native shell.'>
  <div class='grid w-full gap-2 sm:grid-cols-2'>
    <div class='rounded-lg bg-muted px-3 py-2'>
      <div class='text-[10px] font-bold uppercase tracking-wide text-muted-foreground'>Interface</div>
      <div class='font-mono text-sm'>v{version}</div>
    </div>
    <div class='rounded-lg bg-muted px-3 py-2'>
      <div class='text-[10px] font-bold uppercase tracking-wide text-muted-foreground'>Native</div>
      <div class='font-mono text-sm'>
        {#await native.version() then nativeVersion}{nativeVersion}{:catch}Unknown{/await}
      </div>
    </div>
    <div class='rounded-lg bg-muted px-3 py-2 sm:col-span-2'>
      <div class='text-[10px] font-bold uppercase tracking-wide text-muted-foreground'>Platform</div>
      <div class='font-mono text-sm'>
        {#if highEntropyValues}
          {#await highEntropyValues then { architecture, platform, platformVersion }}
            {platform} {platformVersion} {architecture}
          {:catch}
            Could not obtain device version
          {/await}
        {:else}
          Could not obtain device version
        {/if}
      </div>
    </div>
  </div>
</SettingCard>

<SettingCard class='md:flex-col md:items-start' title='Links' description='Project resources and community links.'>
  <div class='flex w-full flex-wrap gap-2'>
    <Button variant='outline' class='gap-2' on:click={() => native.openURL('https://github.com/Apfelchorle/anesa')}>
      <ExternalLink size={14} aria-hidden='true' />
      GitHub Repository
    </Button>
    <Button variant='outline' class='gap-2' on:click={() => native.openURL('https://github.com/sponsors/ThaUnknown/')}>
      <ExternalLink size={14} aria-hidden='true' />
      Support the Upstream Project
    </Button>
  </div>
</SettingCard>
