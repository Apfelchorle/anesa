<script lang='ts'>
  import { toast } from 'svelte-sonner'

  import SettingCard from '#lib/components/SettingCard.svelte'
  import { Button } from '#lib/components/ui/button'
  import { SingleCombo } from '#lib/components/ui/combobox'
  import { Switch } from '#lib/components/ui/switch'
  import { storage } from '#lib/modules/anilist/urql-client'
  import { unlockAniListImages } from '#lib/modules/images'
  import native from '#lib/modules/native'
  import { settings, SUPPORTS, debug } from '#lib/modules/settings'
  import { readFile, saveFile } from '#lib/utils'

  const debugOpts = {
    '': 'None',
    '*': 'All',
    'torrent:*,webtorrent:*,simple-peer,bittorrent-protocol,bittorrent-dht,bittorrent-lsd,torrent-discovery,bittorrent-tracker:*,ut_metadata,nat-pmp,nat-api': 'Torrent',
    'ui:*': 'Interface'
  }

  async function copyLogs () {
    try {
      await saveFile(await native.getLogs(), 'hayase-logs', 'ansi')
      toast.success('Copied to clipboard', {
        description: 'Copied log contents to clipboard'
      })
    } catch (error) {
      const err = error as Error
      toast.error('Failed to copy logs!', {
        description: err.message,
        duration: 15_000
      })
    }
  }

  async function importSettings () {
    try {
      $settings = await readFile()
      native.restart()
    } catch (error) {
      toast.error('Failed to import settings', {
        description: 'Failed to import settings from file, make sure the selected file is valid JSON.'
      })
    }
  }
  async function exportSettings () {
    try {
      await saveFile($settings, 'hayase-settings')
    } catch (error) {
      toast.error('Failed to export settings', {
        description: 'Failed to export settings to file.'
      })
    }
  }
  async function reset () {
    localStorage.clear()
    await storage.clear()
    native.restart()
  }
  async function verifyAniListImages () {
    try {
      await unlockAniListImages()
    } catch (error) {
      const err = error as Error
      toast.error('AniList verification failed', {
        description: err.message || 'Could not verify AniList images.'
      })
    }
  }
</script>

<div class='space-y-2'>
  <h3 class='text-xl font-bold'>App</h3>
  <p class='text-sm text-muted-foreground'>Import, export, reset and debugging tools for the application.</p>
</div>

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Settings Data</div>
{#if !SUPPORTS.isAndroid && !SUPPORTS.isIOS}
  <SettingCard let:id title='Hide App To Tray' description='Makes the app hide to tray instead of closing when you close the window. This is useful if you want to keep the torrent client open in the background to seed/leech.'>
    <Switch {id} bind:checked={$settings.hideToTray} />
  </SettingCard>
{/if}
{#if !SUPPORTS.isAndroid && !SUPPORTS.isIOS}
  <SettingCard let:id title='Background Sleep Mode' description='After an hour in the background with nothing playing, slows downloads to 1% of your speed limit and puts the window away until you return.'>
    <Switch {id} bind:checked={$settings.sleepMode} />
  </SettingCard>
{/if}
<div class='grid grid-cols-1 gap-2 md:grid-cols-3'>
  <Button on:click={importSettings} class='font-bold'>Import Settings From File</Button>
  <Button on:click={exportSettings} class='font-bold'>Export Settings To File</Button>
  <Button on:click={reset} variant='destructive' class='font-bold'>Reset Everything To Default</Button>
</div>

<SettingCard title='Verify AniList Images' description='AniList image CDN is protected by Cloudflare. If covers or avatars fail to load, open a verification window, solve the challenge, and reload the app.'>
  <Button on:click={verifyAniListImages} variant='secondary' class='font-bold'>Verify</Button>
</SettingCard>

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Debugging</div>
<SettingCard let:id title='Logging Levels' description='Enable logging of specific parts of the app. These logs are saved in the app log directory under %LOCALAPPDATA% on Windows or ~/.local/share on Linux.'>
  <SingleCombo bind:value={$debug} items={debugOpts} {id} class='w-32 shrink-0' />
</SettingCard>

<SettingCard title='Debug page' description='Go to the debug page to access additional debugging features.'>
  <Button href='/#/app/debug' variant='secondary' class='font-bold'>Go to Debug Page</Button>
</SettingCard>

{#if SUPPORTS.isAndroid}
  <SettingCard title='Open WebView Devtools' description={'Open devtools for the system WebView, this allows to specify performance flags to improve performance.\n\nYou can read more about this on https://wiki.hayase.watch'}>
    <Button on:click={native.openUIDevtools} variant='secondary' class='font-bold'>Open Devtools</Button>
  </SettingCard>
{/if}

{#if !SUPPORTS.isAndroid && !SUPPORTS.isIOS}
  <SettingCard title='Log Output' description='Save debug logs to a file. Once you enable a logging level you can use this to quickly copy the created logs to clipboard instead of navigating to the log file in directories.'>
    <Button on:click={copyLogs} variant='secondary' class='font-bold'>Copy To Clipboard</Button>
  </SettingCard>

  <SettingCard title='Open UI Devtools' description="Open devtools for the UI process, this allows to inspect media playback information, rendering performance and more. DO NOT PASTE ANY CODE IN THERE, YOU'RE LIKELY BEING SCAMMED IF SOMEONE TELLS YOU TO!">
    <Button on:click={native.openUIDevtools} variant='secondary' class='font-bold'>Open Devtools</Button>
  </SettingCard>
{/if}
