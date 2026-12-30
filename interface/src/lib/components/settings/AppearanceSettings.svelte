<script lang='ts'>
  import Check from '@lucide/svelte/icons/check'
  import Download from '@lucide/svelte/icons/download'
  import History from '@lucide/svelte/icons/history'
  import Play from '@lucide/svelte/icons/play'
  import Search from '@lucide/svelte/icons/search'
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal'
  import Sparkles from '@lucide/svelte/icons/sparkles'
  import Users from '@lucide/svelte/icons/users'
  import { toast } from 'svelte-sonner'

  import type { DesignMode, TabDesignKey } from '#lib/modules/settings/defaults'

  import SettingCard from '#lib/components/SettingCard.svelte'
  import TabToggle from '#lib/components/TabToggle.svelte'
  import { Button } from '#lib/components/ui/button'
  import { SingleCombo } from '#lib/components/ui/combobox'
  import * as Dialog from '#lib/components/ui/dialog'
  import { Input } from '#lib/components/ui/input'
  import { Slider } from '#lib/components/ui/slider'
  import { Switch } from '#lib/components/ui/switch'
  import * as ToggleGroup from '#lib/components/ui/toggle-group'
  import { navigate } from '#lib/modules/navigate'
  import { defaults, settings, SUPPORTS } from '#lib/modules/settings'
  import { cn, readFile, saveFile } from '#lib/utils'

  const angle = {
    default: 'Default',
    d3d9: 'D3D9',
    d3d11: 'D3D11',
    warp: 'Warp',
    gl: 'GL',
    gles: 'GLES',
    swiftshader: 'SwiftShader',
    vulkan: 'Vulkan',
    metal: 'Metal'
  }

  let value = [$settings.uiScale]
  let prevScale = $settings.uiScale
  let dialogOpen = false
  let countdown = 10
  let countdownInterval: ReturnType<typeof setInterval>

  function saveScale () {
    prevScale = $settings.uiScale
    $settings.uiScale = value[0]!
    dialogOpen = true
    countdown = 10
    clearInterval(countdownInterval)
    countdownInterval = setInterval(() => {
      countdown--
      if (countdown <= 0) revertScale()
    }, 1000)
  }

  function keep () {
    clearInterval(countdownInterval)
    prevScale = $settings.uiScale
    dialogOpen = false
  }

  function revertScale () {
    clearInterval(countdownInterval)
    $settings.uiScale = prevScale
    value = [prevScale]
    dialogOpen = false
  }

  let prevTheme = $settings.theme
  $: if (!$settings.theme) {
    $settings.theme = prevTheme
  } else {
    prevTheme = $settings.theme
  }

  const themes = [
    { value: 'default', label: 'Blackout' },
    { value: 'light', label: 'Whiteout' },
    { value: 'catppuccin', label: 'Catppuccin' },
    { value: 'dracula', label: 'Dracula' },
    { value: 'gruvbox', label: 'Gruvbox' },
    { value: 'lavender', label: 'Lavender' },
    { value: 'system', label: 'System' },
    { value: 'custom', label: 'Custom' }
  ]

  const customVarDefs = [
    { key: '--custom-background', label: 'Background' },
    { key: '--custom-foreground', label: 'Foreground' },
    { key: '--custom-muted', label: 'Muted' },
    { key: '--custom-muted-foreground', label: 'Muted Foreground' },
    { key: '--custom-card', label: 'Card' },
    { key: '--custom-card-foreground', label: 'Card Foreground' },
    { key: '--custom-popover', label: 'Popover' },
    { key: '--custom-popover-foreground', label: 'Popover Foreground' },
    { key: '--custom-border', label: 'Border' },
    { key: '--custom-input', label: 'Input' },
    { key: '--custom-primary', label: 'Primary' },
    { key: '--custom-primary-foreground', label: 'Primary Foreground' },
    { key: '--custom-secondary', label: 'Secondary' },
    { key: '--custom-secondary-foreground', label: 'Secondary Foreground' },
    { key: '--custom-accent', label: 'Accent' },
    { key: '--custom-accent-foreground', label: 'Accent Foreground' },
    { key: '--custom-destructive', label: 'Destructive' },
    { key: '--custom-destructive-foreground', label: 'Destructive Foreground' },
    { key: '--custom-ring', label: 'Ring' }
  ] as const

  const titleTypes = {
    ANILIST: 'Anilist Account Preference',
    ROMAJI: 'Romaji (Shingeki no Kyojin)',
    ENGLISH: 'English (Attack on Titan)',
    NATIVE: 'Native (進撃の巨人)'
  } as const

  const sidebarLogos = {
    app: 'App Logo',
    pfp: 'Profile Picture'
  } as const

  const designItems: Array<{ key: TabDesignKey | 'menuStyle', label: string, description: string, icon: typeof Play }> = [
    { key: 'player', label: 'Video Player', description: 'Floating glass dock, optical seekbar & HUD vs original gradient controls.', icon: Play },
    { key: 'menuStyle', label: 'Player Menu', description: 'Liquid Glass floating popover menu vs original Hayase tree menu.', icon: SlidersHorizontal },
    { key: 'search', label: 'Search', description: 'Refractive search capsule & glass filter deck vs original flat layout.', icon: Search },
    { key: 'w2g', label: 'Watch Together', description: 'Glass lobby header, frosted bubbles & peer card vs original chat layout.', icon: Users },
    { key: 'downloads', label: 'Downloads', description: 'Glass telemetry strip & translucent table shell vs original table.', icon: Download },
    { key: 'history', label: 'History', description: 'Frosted episode cards & glass progress rails vs original list.', icon: History }
  ]

  function getDesign (key: TabDesignKey | 'menuStyle'): DesignMode {
    return key === 'menuStyle' ? $settings.menuStyle : $settings.tabDesigns[key]
  }

  function setDesign (key: TabDesignKey | 'menuStyle', mode: DesignMode) {
    if (key === 'menuStyle') {
      $settings.menuStyle = mode
    } else {
      $settings.tabDesigns = { ...$settings.tabDesigns, [key]: mode }
    }
  }

  function setAllDesigns (mode: DesignMode) {
    $settings.menuStyle = mode
    $settings.tabDesigns = {
      player: mode,
      search: mode,
      w2g: mode,
      downloads: mode,
      history: mode
    }
    toast.success(mode === 'modern' ? 'Switched all tabs to Modern (Liquid Glass)' : 'Switched all tabs to Classic (Hayase Original)')
  }

  $: allModern = $settings.menuStyle === 'modern' && Object.values($settings.tabDesigns).every(v => v === 'modern')
  $: allClassic = $settings.menuStyle === 'classic' && Object.values($settings.tabDesigns).every(v => v === 'classic')

  function resetCustomTheme () {
    $settings.customThemeColors = { ...defaults.customThemeColors }
  }

  async function exportCustomTheme () {
    try {
      await saveFile($settings.customThemeColors, 'hayase-custom-theme')
    } catch (error) {
      toast.error('Failed to copy custom theme', {
        description: (error as Error).message
      })
    }
  }

  async function importCustomTheme () {
    try {
      const parsed = await readFile()
      for (const k in parsed) {
        if (!customVarDefs.some(({ key }) => key === k)) {
          throw new Error('Invalid custom theme format')
        }
      }
      $settings.customThemeColors = { ...defaults.customThemeColors, ...parsed }
    } catch (error) {
      toast.error('Failed to paste custom theme', {
        description: (error as Error).message
      })
    }
  }
</script>

<div class='space-y-2'>
  <h3 class='text-xl font-bold'>Appearance</h3>
  <p class='text-sm text-muted-foreground'>Themes, display preferences, scaling and motion. Changes apply instantly across the app.</p>
</div>

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Design Style</div>
<SettingCard class='md:flex-col md:items-start gap-4' title='Interface Design Setup' description='Choose between Modern (Liquid Glass redesign) and Classic (Hayase original design) for each tab, or switch everything at once.'>
  <div class='flex flex-wrap items-center justify-between gap-3 w-full'>
    <div class='flex items-center gap-2'>
      <span class={cn(
        'inline-flex items-center gap-1.5 rounded-full px-3 py-1 text-xs font-semibold',
        allModern ? 'liquid-chip text-foreground' : allClassic ? 'border border-border bg-muted text-muted-foreground' : 'border border-primary/30 bg-primary/10 text-primary'
      )}>
        <Sparkles size={12} />
        {allModern ? 'All Modern' : allClassic ? 'All Classic' : 'Custom Mix'}
      </span>
    </div>
    <div class='flex flex-wrap items-center gap-2'>
      <Button
        size='sm'
        variant={allModern ? 'default' : 'outline'}
        class={cn('rounded-full gap-1.5', allModern && 'liquid-lens')}
        on:click={() => setAllDesigns('modern')}>
        <Sparkles size={14} />
        Set all to Modern
      </Button>
      <Button
        size='sm'
        variant={allClassic ? 'default' : 'outline'}
        class='rounded-full'
        on:click={() => setAllDesigns('classic')}>
        Set all to Classic
      </Button>
    </div>
  </div>
  <div class='grid w-full gap-2.5 sm:grid-cols-2'>
    {#each designItems as item (item.key)}
      {@const currentMode = getDesign(item.key)}
      <div class='liquid-card flex flex-col justify-between gap-3 rounded-2xl p-3.5'>
        <div class='flex items-start gap-2.5'>
          <div class='grid size-8 shrink-0 place-items-center rounded-xl bg-primary/12 text-primary'>
            <svelte:component this={item.icon} size={16} />
          </div>
          <div class='min-w-0'>
            <div class='text-sm font-bold leading-tight'>{item.label}</div>
            <div class='mt-0.5 text-xs text-muted-foreground leading-snug'>{item.description}</div>
          </div>
        </div>
        <div class='grid grid-cols-2 gap-1 rounded-full border border-border/60 bg-background/40 p-1' role='group' aria-label={`${item.label} design`}>
          <button
            type='button'
            class={cn(
              'rounded-full px-3 py-1.5 text-xs font-semibold transition-all duration-200',
              currentMode === 'modern'
                ? 'liquid-lens shadow-sm'
                : 'text-muted-foreground hover:text-foreground'
            )}
            aria-pressed={currentMode === 'modern'}
            on:click={() => setDesign(item.key, 'modern')}>
            Modern
          </button>
          <button
            type='button'
            class={cn(
              'rounded-full px-3 py-1.5 text-xs font-semibold transition-all duration-200',
              currentMode === 'classic'
                ? 'bg-secondary text-secondary-foreground shadow-sm'
                : 'text-muted-foreground hover:text-foreground'
            )}
            aria-pressed={currentMode === 'classic'}
            on:click={() => setDesign(item.key, 'classic')}>
            Classic
          </button>
        </div>
      </div>
    {/each}
  </div>
</SettingCard>

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Display</div>
<SettingCard title='Title Language' description='What language should anime titles be displayed in.' let:id>
  <SingleCombo bind:value={$settings.titleType} items={titleTypes} {id} class='w-60 shrink-0' />
</SettingCard>
<SettingCard let:id title='Sidebar Logo' description='What the sidebar logo should be: the app logo or your profile picture.'>
  <SingleCombo bind:value={$settings.sidebarLogo} items={sidebarLogos} {id} class='w-60 shrink-0' />
</SettingCard>
<SettingCard let:id title='Show Hentai' description={'Shows hentai content throughout the app. If disabled all hentai content will be hidden and not shown in search results, but shown if present in your list.\n\nThis is also an AniList account setting, so make sure it is enabled in account settings as well to avoid inconsistencies.'}>
  <Switch {id} bind:checked={$settings.showHentai} />
</SettingCard>
<SettingCard let:id title='Hide Spoilers' description='Hides potential spoilers such as titles, descriptions, episode images and ratings throughout the app.'>
  <Switch {id} bind:checked={$settings.hideSpoilers} />
</SettingCard>
<SettingCard let:id title='Watch Time' description='Shows estimated watch time on anime pages and your AniList watch time total on the Accounts card. Disabling also stops the extra watch-time lookup.'>
  <Switch {id} bind:checked={$settings.showWatchTime} />
</SettingCard>

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Theme</div>
<SettingCard let:id title='Legacy UI' description='Use a flatter classic interface with square corners, no glass blur, no decorative motion and no view transitions. Applies instantly.'>
  <Switch {id} bind:checked={$settings.legacyUI} />
</SettingCard>
<SettingCard class='md:flex-col md:items-start' title='Color Theme' description='Select a color theme for the interface.'>
  <ToggleGroup.Root type='single' bind:value={$settings.theme} asChild let:builder variant='ghost'>
    <div class='grid sm:grid-cols-2 gap-3 w-full' use:builder.action {...builder} on:keydown|capture|stopPropagation={navigate}>
      {#each themes as { value, label } (value)}
        <ToggleGroup.Item {value} class='{value === 'default' ? 'theme-default' : 'theme-' + value} relative flex h-32 w-full flex-col items-stretch justify-start overflow-hidden rounded-2xl border border-border/70 bg-background p-4 text-left text-foreground shadow-[inset_0_1px_0_0_rgb(255_255_255_/_0.08),0_8px_24px_-16px_rgb(0_0_0_/_0.6)] transition-[background-color,border-color,box-shadow] duration-200 hover:border-foreground/25 data-[state=on]:border-primary/60 data-[state=on]:ring-2 data-[state=on]:ring-primary/50'>
          <div class='flex items-center justify-between gap-2'>
            <div class='text-base font-bold'>{label}</div>
            {#if $settings.theme === value}
              <div class='flex size-5 shrink-0 items-center justify-center rounded-full bg-primary text-primary-foreground'>
                <Check size={12} strokeWidth={3} />
              </div>
            {/if}
          </div>
          <div class='mt-4 flex items-center gap-2'>
            <div class='h-6 w-12 rounded-lg border border-border/60' style='background: var(--background)' />
            <div class='h-6 w-6 rounded-full border border-border/60' style='background: var(--foreground)' />
            <div class='h-6 w-6 rounded-full border border-border/60' style='background: var(--primary)' />
            <div class='h-6 w-6 rounded-full border border-border/60' style='background: var(--accent)' />
            <div class='h-6 w-6 rounded-full border border-border/60' style='background: var(--muted)' />
          </div>
        </ToggleGroup.Item>
      {/each}
    </div>
  </ToggleGroup.Root>
</SettingCard>
{#if $settings.theme === 'custom'}
  <SettingCard class='md:flex-col md:items-start' title='Custom Theme Colors' description='Customize each color variable for the custom theme.'>
    <div class='grid grid-cols-1 gap-x-6 gap-y-3 sm:grid-cols-2 w-full'>
      {#each customVarDefs as def (def.key)}
        <div class='flex items-center gap-2 text-sm text-muted-foreground'>
          <Input type='color' aria-label={`${def.label} color`} bind:value={$settings.customThemeColors[def.key]} class='size-8 shrink-0 cursor-pointer border-0 p-0 [&::-webkit-color-swatch-wrapper]:p-0 [&::-webkit-color-swatch]:border-none [&::-webkit-color-swatch]:rounded-lg' />
          <span>{def.label}</span>
        </div>
      {/each}
    </div>
    <div class='flex flex-wrap gap-2 mt-4'>
      <Button variant='destructive' on:click={resetCustomTheme}>Reset</Button>
      <Button variant='secondary' on:click={importCustomTheme}>Import</Button>
      <Button variant='secondary' on:click={exportCustomTheme}>Export</Button>
    </div>
  </SettingCard>
{/if}

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Visible Tabs</div>
<SettingCard class='md:flex-col md:items-start' title='Navigation Tabs' description='Choose which tabs appear in the sidebar and mobile menu. Settings and Support stay visible so you can always change them back.'>
  <div class='grid w-full gap-2 sm:grid-cols-2 xl:grid-cols-3'>
    <TabToggle id='toggle-home-tab' label='Home' description='Trending & seasonal picks' bind:checked={$settings.showHomeTab} />
    <TabToggle id='toggle-search-tab' label='Search' description='Browse anime by filter' bind:checked={$settings.showSearchTab} />
    <TabToggle id='toggle-manga-tab' label='Manga' description='Manga browse & search' bind:checked={$settings.showMangaTab} />
    <TabToggle id='toggle-schedule-tab' label='Schedule' description='Weekly airing calendar' bind:checked={$settings.showScheduleTab} />
    <TabToggle id='toggle-together-tab' label='Together' description='Watch together lobbies' bind:checked={$settings.showTogetherTab} />
    <TabToggle id='toggle-chat-tab' label='Chat' description='Global chat' bind:checked={$settings.showChatTab} />
    <TabToggle id='toggle-client-tab' label='Client' description='Torrents & downloads' bind:checked={$settings.showClientTab} />
    <TabToggle id='toggle-history-tab' label='History' description='Recently watched episodes' bind:checked={$settings.showHistoryTab} />
    <TabToggle id='toggle-notifications-tab' label='Notifications' description='Release notifications' bind:checked={$settings.showNotificationsTab} />
    <TabToggle id='toggle-profile-tab' label='Profile' description='AniList profile shortcut' bind:checked={$settings.showProfileTab} />
  </div>
</SettingCard>
<SettingCard class='md:flex-col md:items-start' title='Detail Page Tabs' description='Choose which extra sections appear on anime and manga pages. Episodes and Details stay available.'>
  <div class='grid w-full gap-2 sm:grid-cols-2 xl:grid-cols-4'>
    <TabToggle id='toggle-relations-tab' label='Relations' description='Sequels & related entries' bind:checked={$settings.showRelationsTab} />
    <TabToggle id='toggle-threads-tab' label='Threads' description='Community discussions' bind:checked={$settings.showThreadsTab} />
    <TabToggle id='toggle-themes-tab' label='Themes' description='Openings & endings (anime)' bind:checked={$settings.showThemesTab} />
    <TabToggle id='toggle-recommendations-tab' label='Recommendations' description='Similar series picks' bind:checked={$settings.showRecommendationsTab} />
  </div>
</SettingCard>

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Layout</div>
<SettingCard let:id title='Navigation Buttons' description="Show backwards/forwards navigation buttons for when mouse buttons aren't available.">
  <Switch {id} bind:checked={$settings.showNavigation} />
</SettingCard>
<SettingCard title='UI Scale' description='Change the zoom level of the interface.' let:id>
  <Slider bind:value min={0.3} max={2.5} step={0.1} {id} class='w-60 shrink-0' on:pointerup={saveScale} on:keyup={saveScale} on:keydown={saveScale} />
  <div class='text-muted-foreground text-xs'>{Number(value[0]).toFixed(1)}</div>
</SettingCard>

{#if !SUPPORTS.isAndroid && !SUPPORTS.isIOS}
  <div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Advanced</div>
  <SettingCard let:id title='Show Details in Discord Rich Presence' description='Shows currently played anime and episode in Discord rich presence.'>
    <Switch {id} bind:checked={$settings.showDetailsInRPC} />
  </SettingCard>
  <SettingCard let:id title='ANGLE Backend' description="What ANGLE backend to use for rendering. DON'T CHANGE WITHOUT REASON! On some Windows machines D3D9 might help with flicker. Changing this setting to something your device doesn't support might prevent Anesa from opening which will require a full reinstall. While Vulkan is an available option it might not be fully supported on Linux." unsupported>
    <SingleCombo bind:value={$settings.angle} items={angle} {id} disabled class='w-40 shrink-0' />
  </SettingCard>
{/if}

<Dialog.Root portal='#root' bind:open={dialogOpen}>
  <Dialog.Content class='max-w-md w-full'>
    <Dialog.Header>
      <Dialog.Title class='font-bold'>Keep this UI scale?</Dialog.Title>
      <Dialog.Description>
        The interface zoom has been changed. Reverting to the previous scale in {countdown} seconds.
      </Dialog.Description>
    </Dialog.Header>
    <Dialog.Footer>
      <Button variant='destructive' on:click={revertScale}>Revert</Button>
      <Button on:click={keep}>Keep Changes</Button>
    </Dialog.Footer>
  </Dialog.Content>
</Dialog.Root>
