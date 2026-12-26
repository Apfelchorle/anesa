<script lang='ts'>
  import SettingCard from '#lib/components/SettingCard.svelte'
  import { Button } from '#lib/components/ui/button'
  import { SingleCombo } from '#lib/components/ui/combobox'
  import { Input } from '#lib/components/ui/input'
  import { Switch } from '#lib/components/ui/switch'
  import * as ToggleGroup from '#lib/components/ui/toggle-group'
  import native from '#lib/modules/native'
  import { navigate } from '#lib/modules/navigate'
  import { settings, languageCodes, playerUpscales, subtitleResolutions, SUPPORTS } from '#lib/modules/settings'
  import { dev } from '$app/env'

  let prevSubStyle = $settings.subtitleStyle
  $: if (!$settings.subtitleStyle) {
    $settings.subtitleStyle = prevSubStyle
  } else {
    prevSubStyle = $settings.subtitleStyle
  }

  async function selectPlayer () {
    $settings.playerPath = await native.selectPlayer()
  }
</script>

<div class='font-weight-bold text-xl font-bold'>Subtitle Settings</div>
<SettingCard title='Subtitle Render Resolution Limit' description="Max resolution to render subtitles at. If your resolution is higher than this setting the subtitles will be upscaled lineary. This will GREATLY improve rendering speeds for complex typesetting for slower devices. It's best to lower this on mobile devices which often have high pixel density where their effective resolution might be ~1440p while having small screens and slow processors.">
  <SingleCombo bind:value={$settings.subtitleRenderHeight} items={subtitleResolutions} class='w-32 shrink-0' />
</SettingCard>

<SettingCard class='md:flex-col md:items-start' title='Subtitle Dialogue Style Overrides' description={'Selectively override the default dialogue style for subtitles. This will not change the style of typesetting [Fancy 3D Signs and Songs].\n\nWarning: the heuristic used for deciding when to override the style is rather rough, and enabling this option can lead to incorrectly rendered subtitles.'}>
  <ToggleGroup.Root type='single' bind:value={$settings.subtitleStyle} asChild let:builder variant='ghost'>
    <div class='grid sm:grid-cols-2 gap-3 w-full' use:builder.action {...builder} on:keydown|capture|stopPropagation={navigate}>
      <ToggleGroup.Item value='none' class='glass-soft relative h-auto aspect-video w-full flex-col gap-2 overflow-hidden p-0 data-[state=on]:border-primary/60 data-[state=on]:ring-2 data-[state=on]:ring-primary/40'>
        <div class='absolute top-3 left-4 text-sm font-bold'>None</div>
        <span class='text-4xl opacity-60'>🚫</span>
      </ToggleGroup.Item>
      <ToggleGroup.Item value='gandhisans' class='glass-soft relative h-auto w-full overflow-hidden p-0 data-[state=on]:border-primary/60 data-[state=on]:ring-2 data-[state=on]:ring-primary/40'>
        <div class='absolute top-3 left-4 rounded-full bg-background/60 px-2.5 py-1 text-xs font-bold backdrop-blur-md'>Gandhi Sans Bold</div>
        <img src='/gandhisans.png' alt='Gandhi Sans Bold subtitle preview' class='w-full' />
      </ToggleGroup.Item>
      <ToggleGroup.Item value='notosans' class='glass-soft relative h-auto w-full overflow-hidden p-0 data-[state=on]:border-primary/60 data-[state=on]:ring-2 data-[state=on]:ring-primary/40'>
        <div class='absolute top-3 left-4 rounded-full bg-background/60 px-2.5 py-1 text-xs font-bold backdrop-blur-md'>Noto Sans Bold</div>
        <img src='/notosans.png' alt='Noto Sans Bold subtitle preview' class='w-full' />
      </ToggleGroup.Item>
      <ToggleGroup.Item value='roboto' class='glass-soft relative h-auto w-full overflow-hidden p-0 data-[state=on]:border-primary/60 data-[state=on]:ring-2 data-[state=on]:ring-primary/40'>
        <div class='absolute top-3 left-4 rounded-full bg-background/60 px-2.5 py-1 text-xs font-bold backdrop-blur-md'>Roboto Bold</div>
        <img src='/roboto.png' alt='Roboto Bold subtitle preview' class='w-full' />
      </ToggleGroup.Item>
    </div>
  </ToggleGroup.Root>
</SettingCard>

<div class='font-weight-bold text-xl font-bold'>Language Settings</div>
<SettingCard title='Preferred Subtitle Language' description="What subtitle language to automatically select when a video is loaded if it exists. This won't find torrents with this language automatically. If not found defaults to English.">
  <SingleCombo bind:value={$settings.subtitleLanguage} items={languageCodes} class='w-36 shrink-0' />
</SettingCard>
<SettingCard title='Preferred Audio Language' description="What audio language to automatically select when a video is loaded if it exists. This won't find torrents with this language automatically. If not found defaults to Japanese.">
  <SingleCombo bind:value={$settings.audioLanguage} items={languageCodes} class='w-36 shrink-0' />
</SettingCard>

<div class='font-weight-bold text-xl font-bold'>Playback Settings</div>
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
  <SingleCombo bind:value={$settings.playerUpscale} items={playerUpscales} class='w-44 shrink-0' />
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

<div class='font-weight-bold text-xl font-bold'>Interface Settings</div>
<SettingCard let:id title='Minimal UI' description='Forces minimalistic player UI, hides controls.'>
  <Switch {id} bind:checked={$settings.minimalPlayerUI} />
</SettingCard>

{#if !SUPPORTS.isIOS}
  <div class='font-weight-bold text-xl font-bold'>External Player Settings</div>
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
