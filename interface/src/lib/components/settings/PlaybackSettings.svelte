<script lang='ts'>
  import SettingCard from '#lib/components/SettingCard.svelte'
  import { Button } from '#lib/components/ui/button'
  import { SingleCombo } from '#lib/components/ui/combobox'
  import { Input } from '#lib/components/ui/input'
  import { Switch } from '#lib/components/ui/switch'
  import native from '#lib/modules/native'
  import { settings, languageCodes, playerUpscales, SUPPORTS } from '#lib/modules/settings'
  import { dev } from '$app/env'

  const spinnerPositions = { below: 'Below', above: 'Above', left: 'Left', right: 'Right' }
  const menuStyles = { classic: 'Classic', modern: 'Modern' }

  async function selectPlayer () {
    $settings.playerPath = await native.selectPlayer()
  }
</script>

<div class='space-y-2'>
  <h3 class='text-xl font-bold'>Playback</h3>
  <p class='text-sm text-muted-foreground'>Audio language, episode progression, player behavior and external players.</p>
</div>

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Language</div>
<SettingCard title='Preferred Audio Language' description="What audio language to automatically select when a video is loaded if it exists. This won't find torrents with this language automatically. If not found defaults to Japanese." let:id>
  <SingleCombo bind:value={$settings.audioLanguage} items={languageCodes} {id} class='w-36 shrink-0' />
</SettingCard>

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Player Behavior</div>
{#if (SUPPORTS.isAndroidTV && SUPPORTS.isUnderPowered) || dev}
  <SettingCard let:id title='Use Custom Video Player' description='Enables the custom video player. This allows you to switch audio and video tracks and has better codec support, at the cost of higher CPU usage.'>
    <Switch {id} bind:checked={$settings.playerCustom} />
  </SettingCard>
{/if}
<SettingCard let:id title='Auto-Play Next Episode' description='Automatically starts playing next episode when a video ends.'>
  <Switch {id} bind:checked={$settings.playerAutoplay} />
</SettingCard>
<SettingCard let:id title='Pause On Lost Visibility' description='Pauses/Resumes video playback when the app loses visibility.'>
  <Switch {id} bind:checked={$settings.playerPause} />
</SettingCard>
<SettingCard let:id title='PiP On Lost Visibility' description='Automatically enters Picture in Picture mode when the app loses visibility.'>
  <Switch {id} bind:checked={$settings.playerAutoPiP} />
</SettingCard>
<SettingCard let:id title='Auto-Complete Episodes' description='Automatically marks episodes as complete when you finish watching them. Requires Account login.'>
  <Switch {id} bind:checked={$settings.playerAutocomplete} />
</SettingCard>
<SettingCard let:id title='Anime4K Upscaling' description='Upscales video 2× with Anime4K WebGL shaders for cleaner line art. Fast and Balanced use lightweight CNN presets; Quality uses the largest 2× preset and is the most demanding. Falls back to the original video when WebGL or shaders are unavailable, and is unavailable during custom player playback.'>
  <SingleCombo bind:value={$settings.playerUpscale} items={playerUpscales} {id} class='w-44 shrink-0' />
</SettingCard>
<SettingCard let:id title='Deband Video' description='Reduces banding [compression artifacts] on dark and compressed videos. High performance impact. Recommended for seasonal web releases, not recommended for high quality blu-ray videos. Ignored while Anime4K upscaling is selected.'>
  <Switch {id} bind:checked={$settings.playerDeband} disabled={$settings.playerUpscale !== 'off'} />
</SettingCard>
<SettingCard let:id title='Seek Duration' description='Seconds to skip forward or backward when using the seek buttons or keyboard shortcuts. Higher values might negatively impact buffering speeds.'>
  <div class='flex items-center relative self-baseline'>
    <Input type='number' inputmode='numeric' pattern='[0-9]*.?[0-9]*' min='1' max='50' bind:value={$settings.playerSeek} {id} class='w-32 shrink-0 pr-12' />
    <div class='shrink-0 absolute right-3 z-10 pointer-events-none text-sm leading-5'>sec</div>
  </div>
</SettingCard>
<SettingCard let:id title='Auto-Skip Intro/Outro' description='Attempt to automatically skip intro and outro. This WILL sometimes skip incorrect chapters, as some of the chapter data is community sourced.'>
  <Switch {id} bind:checked={$settings.playerSkip} />
</SettingCard>
<SettingCard let:id title='Auto-Skip Filler' description='Automatically skip filler episodes. This WILL skip ENTIRE episodes.'>
  <Switch {id} bind:checked={$settings.playerSkipFiller} />
</SettingCard>

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Player Interface</div>
<SettingCard let:id title='Player Menu Style' description='Classic uses the flat tree menu, Modern uses the animated Liquid Glass menu.'>
  <SingleCombo bind:value={$settings.menuStyle} items={menuStyles} {id} class='w-40 shrink-0' />
</SettingCard>
<SettingCard let:id title='Player Menu Stripes' description='Shows the diagonal white lines behind the classic right-click and options menu in the player.'>
  <Switch {id} bind:checked={$settings.playerMenuStripes} disabled={$settings.menuStyle === 'modern'} />
</SettingCard>
<SettingCard let:id title='Loading Spinner Position' description='Where the circle spinner sits next to the title while a video loads.'>
  <SingleCombo bind:value={$settings.playerLoadingSpinnerPosition} items={spinnerPositions} {id} class='w-36 shrink-0' />
</SettingCard>
<SettingCard let:id title='Minimal UI' description='Forces minimalistic player UI, hides controls.'>
  <Switch {id} bind:checked={$settings.minimalPlayerUI} />
</SettingCard>

{#if !SUPPORTS.isIOS}
  <div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>External Player</div>
  <SettingCard let:id title='Enable External Player' description='Opens a custom user-picked external video player to play video, instead of using the built-in one.'>
    <Switch {id} bind:checked={$settings.enableExternal} />
  </SettingCard>
  {#if !SUPPORTS.isAndroid}
    <SettingCard let:id title='External Video Player' description='Executable for an external video player. Make sure the player supports HTTP sources.'>
      <div class='flex'>
        <Input type='url' bind:value={$settings.playerPath} readonly {id} class='w-32 shrink-0 rounded-r-none pointer-events-none' />
        <Button class='rounded-l-none font-bold' on:click={selectPlayer} variant='secondary'>Select</Button>
      </div>
    </SettingCard>
  {/if}
{/if}
