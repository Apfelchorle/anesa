<script lang='ts'>
  import SettingCard from '#lib/components/SettingCard.svelte'
  import { SingleCombo } from '#lib/components/ui/combobox'
  import { Extensions } from '#lib/components/ui/extensions'
  import { Switch } from '#lib/components/ui/switch'
  import { lookupPreferences, settings, videoResolutions } from '#lib/modules/settings'
</script>

<div class='space-y-2'>
  <h3 class='text-xl font-bold'>Extensions</h3>
  <p class='text-sm text-muted-foreground'>Torrent lookup preferences and installed extension sources.</p>
</div>

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Lookup</div>
<SettingCard let:id title='Torrent Quality' description="What quality to use when trying to find torrents. None might rarely find less results than specific qualities. This doesn't exclude other qualities from being found like 4K or weird DVD resolutions. Non-1080p resolutions might not be available for all shows, or find way less results.">
  <SingleCombo bind:value={$settings.searchQuality} items={videoResolutions} {id} class='w-32 shrink-0' />
</SettingCard>
<SettingCard let:id title='Auto-Select Torrents' description='Automatically selects torrents based on quality and amount of seeders. Disable this to have more precise control over played torrents.'>
  <Switch {id} bind:checked={$settings.searchAutoSelect} />
</SettingCard>
<SettingCard let:id title='Lookup Preference' description='What to prioritize when looking for and sorting results. Quality will focus on the best quality available which often means big file sizes, Size will focus on the smallest file size available, and Availability will pick results with the most peers regardless of size and quality.'>
  <SingleCombo bind:value={$settings.lookupPreference} items={lookupPreferences} {id} class='w-32 shrink-0' />
</SettingCard>

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Installed Extensions</div>
<Extensions />
