<script lang='ts'>
  import SettingCard from '#lib/components/SettingCard.svelte'
  import { Switch } from '#lib/components/ui/switch'
  import { settings } from '#lib/modules/settings'
</script>

<div class='space-y-2'>
  <h3 class='text-xl font-bold'>Notifications</h3>
  <p class='text-sm text-muted-foreground'>Release alerts and notification center behavior.</p>
</div>

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Alerts</div>
<SettingCard let:id title='Release Notifications' description='Shows a notification when a new episode of a series on your AniList watching list has aired.'>
  <Switch {id} bind:checked={$settings.releaseNotifications} />
</SettingCard>
