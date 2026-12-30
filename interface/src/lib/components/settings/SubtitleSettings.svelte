<script lang='ts'>
  import SettingCard from '#lib/components/SettingCard.svelte'
  import { Button } from '#lib/components/ui/button'
  import { SingleCombo } from '#lib/components/ui/combobox'
  import { Input } from '#lib/components/ui/input'
  import { Switch } from '#lib/components/ui/switch'
  import * as ToggleGroup from '#lib/components/ui/toggle-group'
  import { navigate } from '#lib/modules/navigate'
  import { settings, languageCodes, subtitleResolutions } from '#lib/modules/settings'
  import { EXTRA_LANGUAGES } from '#lib/modules/torrent/translate'

  function swapColors () {
    const { subtitleVoiceStartColor: start, subtitleVoiceEndColor: end } = $settings
    $settings.subtitleVoiceStartColor = end
    $settings.subtitleVoiceEndColor = start
  }

  const colorClass = 'size-8 shrink-0 cursor-pointer border-0 p-0 [&_input::-webkit-color-swatch-wrapper]:p-0 [&_input::-webkit-color-swatch]:border-none [&_input::-webkit-color-swatch]:rounded-lg'

  $: modern = !$settings.legacyUI

  let prevSubStyle = $settings.subtitleStyle
  $: if (!$settings.subtitleStyle) {
    $settings.subtitleStyle = prevSubStyle
  } else {
    prevSubStyle = $settings.subtitleStyle
  }
</script>

<div class='space-y-2'>
  <h3 class='text-xl font-bold'>Subtitles</h3>
  <p class='text-sm text-muted-foreground'>Rendering style, resolution limits and preferred subtitle language.</p>
</div>

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Rendering</div>
<SettingCard title='Subtitle Render Resolution Limit' description="Max resolution to render subtitles at. If your resolution is higher than this setting the subtitles will be upscaled lineary. This will GREATLY improve rendering speeds for complex typesetting for slower devices. It's best to lower this on mobile devices which often have high pixel density where their effective resolution might be ~1440p while having small screens and slow processors." let:id>
  <SingleCombo bind:value={$settings.subtitleRenderHeight} items={subtitleResolutions} {id} class='w-32 shrink-0' />
</SettingCard>
<SettingCard class='md:flex-col md:items-start' title='Subtitle Dialogue Style Overrides' description={'Selectively override the default dialogue style for subtitles. This will not change the style of typesetting [Fancy 3D Signs and Songs].\n\nWarning: the heuristic used for deciding when to override the style is rather rough, and enabling this option can lead to incorrectly rendered subtitles.'}>
  <ToggleGroup.Root type='single' bind:value={$settings.subtitleStyle} asChild let:builder variant='ghost'>
    <div class='grid sm:grid-cols-2 gap-3 w-full' use:builder.action {...builder} on:keydown|capture|stopPropagation={navigate}>
      <ToggleGroup.Item value='none' class={modern ? 'relative isolate h-auto aspect-video w-full flex-col gap-2 overflow-hidden p-0 data-[state=on]:border-primary/60 data-[state=on]:ring-2 data-[state=on]:ring-primary/40' : 'glass-soft relative h-auto aspect-video w-full flex-col gap-2 overflow-hidden p-0 data-[state=on]:border-primary/60 data-[state=on]:ring-2 data-[state=on]:ring-primary/40'}>
        <div class='absolute top-3 left-4 text-sm font-bold'>None</div>
        <span class='text-4xl opacity-60' aria-hidden='true'>🚫</span>
      </ToggleGroup.Item>
      <ToggleGroup.Item value='gandhisans' class={modern ? 'relative isolate h-auto w-full overflow-hidden p-0 data-[state=on]:border-primary/60 data-[state=on]:ring-2 data-[state=on]:ring-primary/40' : 'glass-soft relative h-auto w-full overflow-hidden p-0 data-[state=on]:border-primary/60 data-[state=on]:ring-2 data-[state=on]:ring-primary/40'}>
        <div class='absolute top-3 left-4 rounded-full bg-background/60 px-2.5 py-1 text-xs font-bold backdrop-blur-md'>Gandhi Sans Bold</div>
        <img src='/gandhisans.png' alt='Gandhi Sans Bold subtitle preview' class='w-full' />
      </ToggleGroup.Item>
      <ToggleGroup.Item value='notosans' class={modern ? 'relative isolate h-auto w-full overflow-hidden p-0 data-[state=on]:border-primary/60 data-[state=on]:ring-2 data-[state=on]:ring-primary/40' : 'glass-soft relative h-auto w-full overflow-hidden p-0 data-[state=on]:border-primary/60 data-[state=on]:ring-2 data-[state=on]:ring-primary/40'}>
        <div class='absolute top-3 left-4 rounded-full bg-background/60 px-2.5 py-1 text-xs font-bold backdrop-blur-md'>Noto Sans Bold</div>
        <img src='/notosans.png' alt='Noto Sans Bold subtitle preview' class='w-full' />
      </ToggleGroup.Item>
      <ToggleGroup.Item value='roboto' class={modern ? 'relative isolate h-auto w-full overflow-hidden p-0 data-[state=on]:border-primary/60 data-[state=on]:ring-2 data-[state=on]:ring-primary/40' : 'glass-soft relative h-auto w-full overflow-hidden p-0 data-[state=on]:border-primary/60 data-[state=on]:ring-2 data-[state=on]:ring-primary/40'}>
        <div class='absolute top-3 left-4 rounded-full bg-background/60 px-2.5 py-1 text-xs font-bold backdrop-blur-md'>Roboto Bold</div>
        <img src='/roboto.png' alt='Roboto Bold subtitle preview' class='w-full' />
      </ToggleGroup.Item>
    </div>
  </ToggleGroup.Root>
</SettingCard>

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Language</div>
<SettingCard title='Preferred Subtitle Language' description="What subtitle language to automatically select when a video is loaded if it exists. This won't find torrents with this language automatically. If not found defaults to English." let:id>
  <SingleCombo bind:value={$settings.subtitleLanguage} items={languageCodes} {id} class='w-36 shrink-0' />
</SettingCard>
<SettingCard class='md:flex-col md:items-start' title='Extra Subtitle Languages' description='Adds an (Auto) track for each chosen language a video does not already have. When you use one, the subtitle text is sent to Google for translation. Nothing is sent otherwise.'>
  <ToggleGroup.Root type='multiple' variant='ghost' bind:value={$settings.subtitleExtraLanguages} class='flex flex-wrap justify-start gap-2'>
    {#each Object.entries(EXTRA_LANGUAGES) as [code, label] (code)}
      <ToggleGroup.Item value={code} class={modern ? 'relative isolate h-9 px-3 data-[state=on]:border-primary/60 data-[state=on]:ring-2 data-[state=on]:ring-primary/40' : 'glass-soft h-9 px-3 data-[state=on]:border-primary/60 data-[state=on]:ring-2 data-[state=on]:ring-primary/40'}>
        {label}
      </ToggleGroup.Item>
    {/each}
  </ToggleGroup.Root>
</SettingCard>
<SettingCard title='Follow Voice' description='Selects subtitles in the spoken language when available. Otherwise, and on translated tracks, each line fades from one color to the other while it is shown.' let:id>
  <Switch {id} bind:checked={$settings.subtitleFollowVoice} />
</SettingCard>
{#if $settings.subtitleFollowVoice}
  <SettingCard title='Follow Voice Colors' description='Start and end color of each line.'>
    <div class='flex items-center gap-2'>
      <Input type='color' aria-label='Start color' bind:value={$settings.subtitleVoiceStartColor} class={colorClass} />
      <Button variant='secondary' class='h-8' on:click={swapColors}>Swap</Button>
      <Input type='color' aria-label='End color' bind:value={$settings.subtitleVoiceEndColor} class={colorClass} />
    </div>
  </SettingCard>
  <div class='rounded-xl bg-black py-6 text-center text-2xl font-bold'>
    <span class='voice-preview' style='--voice-start: {$settings.subtitleVoiceStartColor}; --voice-end: {$settings.subtitleVoiceEndColor}'>This is how a line will look</span>
  </div>
{/if}

<style>
  .voice-preview {
    color: var(--voice-end);
    animation: voice-preview 3s linear infinite;
  }

  @keyframes voice-preview {
    from { color: var(--voice-start); }
    to { color: var(--voice-end); }
  }

  @media (prefers-reduced-motion: reduce) {
    .voice-preview { animation: none; }
  }
</style>
