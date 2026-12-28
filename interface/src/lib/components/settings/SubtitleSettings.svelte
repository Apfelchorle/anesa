<script lang='ts'>
  import SettingCard from '#lib/components/SettingCard.svelte'
  import { SingleCombo } from '#lib/components/ui/combobox'
  import * as ToggleGroup from '#lib/components/ui/toggle-group'
  import { navigate } from '#lib/modules/navigate'
  import { settings, languageCodes, subtitleResolutions } from '#lib/modules/settings'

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
      <ToggleGroup.Item value='none' class='glass-soft relative h-auto aspect-video w-full flex-col gap-2 overflow-hidden p-0 data-[state=on]:border-primary/60 data-[state=on]:ring-2 data-[state=on]:ring-primary/40'>
        <div class='absolute top-3 left-4 text-sm font-bold'>None</div>
        <span class='text-4xl opacity-60' aria-hidden='true'>🚫</span>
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

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Language</div>
<SettingCard title='Preferred Subtitle Language' description="What subtitle language to automatically select when a video is loaded if it exists. This won't find torrents with this language automatically. If not found defaults to English." let:id>
  <SingleCombo bind:value={$settings.subtitleLanguage} items={languageCodes} {id} class='w-36 shrink-0' />
</SettingCard>
