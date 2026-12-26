<script lang='ts'>
  import ChevronDown from '@lucide/svelte/icons/chevron-down'
  import RefreshCw from '@lucide/svelte/icons/refresh-cw'
  import ShieldCheck from '@lucide/svelte/icons/shield-check'
  import { onMount } from 'svelte'
  import { toast } from 'svelte-sonner'

  import type { TorrentSecurityReport, TorrentSecurityStatus } from '#lib/modules/torrent-security'

  import SettingCard from '#lib/components/SettingCard.svelte'
  import UnsupportedNotice from '#lib/components/UnsupportedNotice.svelte'
  import { Button } from '#lib/components/ui/button'
  import { SingleCombo } from '#lib/components/ui/combobox'
  import { Input } from '#lib/components/ui/input'
  import { Switch } from '#lib/components/ui/switch'
  import native from '#lib/modules/native'
  import { settings, SUPPORTS } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  const securityStatusLabels: Record<TorrentSecurityStatus, string> = {
    pass: 'Pass',
    warn: 'Warn',
    fail: 'Fail',
    info: 'Info',
    unknown: 'Unknown'
  }

  let securityReport: TorrentSecurityReport | null = null
  let securityError = ''
  let securityLoading = false
  let securityRequest = 0
  let expandedFindings = new Set<string>()
  let scanSetting = $settings.torrentSecurityScan

  function toggleFinding (id: string) {
    const next = new Set(expandedFindings)
    if (next.has(id)) next.delete(id)
    else next.add(id)
    expandedFindings = next
  }

  async function runSecurityScan () {
    if (!$settings.torrentSecurityScan) return
    const request = ++securityRequest
    securityLoading = true
    securityError = ''
    try {
      await native.setTorrentSecurityScan(true)
      if (request !== securityRequest) return
      const report = await native.torrentSecurityReport()
      if (request !== securityRequest) return
      securityReport = report
      expandedFindings = new Set()
    } catch (error) {
      if (request !== securityRequest) return
      securityReport = null
      securityError = error instanceof Error ? error.message : String(error)
    } finally {
      if (request === securityRequest) securityLoading = false
    }
  }

  function clearSecurityReport () {
    securityRequest++
    securityReport = null
    securityError = ''
    securityLoading = false
    expandedFindings = new Set()
  }

  $: if ($settings.torrentSecurityScan !== scanSetting) {
    scanSetting = $settings.torrentSecurityScan
    if (scanSetting) {
      runSecurityScan().catch(() => {})
    } else {
      clearSecurityReport()
    }
  }

  onMount(() => {
    if ($settings.torrentSecurityScan) runSecurityScan().catch(() => {})
  })

  async function selectDownloadFolder (type?: string) {
    try {
      $settings.torrentPath = await native.selectDownload(type as 'cache' | 'internal' | 'sdcard' | undefined)
    } catch (error) {
      toast.error('Failed to select download folder. Please try again.', {
        description: error instanceof Error ? error.message : 'Unknown error occurred.',
        duration: 15_000
      })
    }
  }

  const androidDirectories = {
    cache: 'Cache',
    internal: 'Internal Storage',
    sdcard: 'SD Card'
  } as const

  const remoteAccessOptions = {
    off: 'Off',
    local: 'This Network',
    localAndRemote: 'Any Network'
  } as const
</script>

<div class='font-weight-bold text-xl font-bold'>Security Settings</div>
<SettingCard let:id title='Torrent Security Scan' description='Checks the running torrent engine and network posture (DHT, PeX, LSD, DoH, public IP, port, NAT mapping, and remote access). Turning this off hides the report, stops automatic scans, and skips public-IP lookups. It never blocks or changes torrents.'>
  <Switch {id} bind:checked={$settings.torrentSecurityScan} />
</SettingCard>
{#if $settings.torrentSecurityScan}
  <div class='glass rounded-2xl p-4 md:p-5 space-y-3'>
    <div class='flex flex-wrap items-center justify-between gap-3'>
      <div class='flex items-center gap-3 min-w-0'>
        <div class='glass-soft flex size-10 shrink-0 items-center justify-center rounded-xl'>
          <ShieldCheck class='size-5 text-primary' />
        </div>
        <div class='min-w-0'>
          <div class='font-bold leading-5'>Engine Security Report</div>
          <div class='text-xs text-muted-foreground truncate'>
            {#if securityLoading}
              Scanning engine and network posture…
            {:else if securityReport}
              Scanned at {new Date(securityReport.scannedAt).toLocaleTimeString()}
            {:else}
              No scan results yet
            {/if}
          </div>
        </div>
      </div>
      <Button size='sm' variant='secondary' class='shrink-0' on:click={() => runSecurityScan()} disabled={securityLoading}>
        <RefreshCw class={cn('size-3.5', securityLoading && 'motion-safe:animate-spin')} />
        {securityLoading ? 'Scanning…' : 'Scan again'}
      </Button>
    </div>

    {#if securityError && !securityReport}
      <div class='glass-soft flex items-center justify-between gap-3 rounded-xl px-3 py-2.5 text-xs'>
        <span class='text-destructive'>{securityError}</span>
        <Button size='xs' variant='outline' on:click={() => runSecurityScan()} disabled={securityLoading}>Retry</Button>
      </div>
    {/if}

    {#if securityLoading && !securityReport}
      <div class='glass-soft rounded-xl px-3 py-3 text-xs text-muted-foreground'>Running engine and network checks with short timeouts…</div>
    {/if}

    {#if securityReport}
      <div class={cn('security-summary rounded-2xl p-3.5', `security-status-${securityReport.overall}`)}>
        <div class='flex flex-wrap items-center gap-2.5'>
          <span class={cn('security-badge rounded-lg px-2 py-0.5 text-[10px] font-bold uppercase tracking-wide', `security-status-${securityReport.overall}`)}>
            {securityStatusLabels[securityReport.overall]}
          </span>
          <span class='text-xs font-medium leading-relaxed text-foreground/85'>{securityReport.summary}</span>
        </div>
      </div>
      <div class='space-y-2'>
        {#each securityReport.findings as finding (finding.id)}
          {@const open = expandedFindings.has(finding.id)}
          <div class={cn('security-row rounded-xl', open && 'security-row-open')}>
            <button
              type='button'
              class='flex w-full items-center gap-2.5 rounded-xl px-3 py-2.5 text-left'
              aria-expanded={open}
              on:click={() => toggleFinding(finding.id)}
            >
              <span class={cn('security-badge shrink-0 rounded-lg px-2 py-0.5 text-[10px] font-bold uppercase tracking-wide', `security-status-${finding.status}`)}>
                {securityStatusLabels[finding.status]}
              </span>
              <span class='min-w-0 truncate text-sm font-semibold'>{finding.title}</span>
              <span class='ml-auto min-w-0 max-w-[42%] truncate text-right font-mono text-[11px] text-muted-foreground'>{finding.value}</span>
              <ChevronDown class={cn('size-4 shrink-0 text-muted-foreground transition-transform duration-200', open && 'rotate-180')} />
            </button>
            {#if open}
              <div class='px-3 pb-3 text-xs leading-relaxed text-muted-foreground'>
                {finding.explanation}
              </div>
            {/if}
          </div>
        {/each}
      </div>
    {/if}
  </div>
{/if}
{#if !SUPPORTS.isIOS}
  {#if !SUPPORTS.isAndroid}
    <SettingCard let:id title='Use DNS Over HTTPS' description='Enables DNS Over HTTPS, useful if your ISP blocks certain domains.'>
      <Switch {id} bind:checked={$settings.enableDoH} />
    </SettingCard>
    <SettingCard let:id title='DNS Over HTTPS URL' description='What URL to use for querying DNS Over HTTPS.'>
      <Input type='url' bind:value={$settings.doHURL} {id} placeholder='https://cloudflare-dns.com/dns-query' class='w-80 shrink-0' />
    </SettingCard>
  {:else}
    <SettingCard title='Use DNS Over HTTPS' description="Enables DNS Over HTTPS, useful if your ISP blocks certain domains. On Android this is a system setting, which cannot be changed here. It's usually named 'Private DNS' or 'DNS over HTTPs'.">
      <Button class='font-bold' on:click={() => native.setDOH('')} variant='secondary'>Configure DoH</Button>
    </SettingCard>
  {/if}
{/if}

<div class='font-weight-bold text-xl font-bold'>Remote Access</div>
<SettingCard title='Remote Access' description='Lets other devices control this torrent client. This network works only on your LAN. Any network also works over the internet and could be insecure.'>
  <SingleCombo bind:value={$settings.remoteAccess} items={remoteAccessOptions} class='w-48 shrink-0' />
</SettingCard>

<div class='font-weight-bold text-xl font-bold'>Torrent Client Settings</div>

<SettingCard let:id title='Torrent Download Location' description={`Path to the folder used to store torrents. By default this is the OS's TEMP/TMP cache folder, which might lose data when your OS tries to reclaim storage.${SUPPORTS.isAndroid ? '\n\nSD Card saves to the Cards Download folder. If SD Card is not available torrents will automatically be saved to the Phone\'s Downloads folder' : ''}`}>
  <div class='flex'>
    <Input type='url' bind:value={$settings.torrentPath} readonly {id} placeholder='/tmp/webtorrent' class='sm:w-60 rounded-r-none pointer-events-none' />
    {#if !SUPPORTS.isAndroid && !SUPPORTS.isIOS}
      <Button class='rounded-l-none font-bold' on:click={() => selectDownloadFolder()} variant='secondary'>Select Folder</Button>
    {:else}
      <SingleCombo bind:value={$settings.androidStorageType} items={androidDirectories} class='w-32 shrink-0 rounded-l-none' onSelected={selectDownloadFolder} />
    {/if}
  </div>
</SettingCard>
<SettingCard let:id title='Persist Files' description="Keeps torrents files instead of deleting them after a new torrent is played. This doesn't seed the files, only keeps them on your drive. This will quickly fill up your storage.">
  <Switch {id} bind:checked={$settings.torrentPersist} />
</SettingCard>
<SettingCard let:id title='Streamed Download' description="Only downloads the data that's directly needed for playback, down to the minute, instead of downloading an entire batch of episodes. Will not buffer ahead more than a few seconds, and will stop downloading once the few second buffer is filled. Saves bandwidth and reduces strain on the peer swarm.">
  <Switch {id} bind:checked={$settings.torrentStreamedDownload} />
</SettingCard>
<SettingCard let:id title='Transfer Speed Limit' description='Download/Upload speed limit for torrents, higher values increase CPU usage, and values higher than your storage write speeds will quickly fill up RAM.'>
  <div class='flex items-center relative self-baseline'>
    <Input type='number' inputmode='numeric' pattern='[0-9]*.?[0-9]*' min='1' max='50' step='0.1' bind:value={$settings.torrentSpeed} {id} class='w-32 shrink-0 pr-12' />
    <div class='shrink-0 absolute right-3 z-10 pointer-events-none text-sm leading-5'>Mb/s</div>
  </div>
</SettingCard>
<SettingCard let:id title='Maximum Connections per Torrent' description='The maximum number of connections allowed for a single torrent. igher values will increase download speeds but might quickly fill up available ports if your ISP limits the maximum allowed number of open connections.'>
  <Input type='number' inputmode='numeric' pattern='[0-9]*' min='1' max='512' bind:value={$settings.maxConns} {id} class='w-32 shrink-0' />
</SettingCard>
<SettingCard let:id title='Global Maximum Connections' description='The maximum number of connections allowed for the whole torrent client at any given time, shared across all torrents. This can be lower than the per-torrent limit when many torrents run at the same time. Increase this if you have hundreds of torrents.'>
  <Input type='number' inputmode='numeric' pattern='[0-9]*' min='1' bind:value={$settings.connectionBudget} {id} class='w-32 shrink-0' />
</SettingCard>
<SettingCard let:id title='Forwarded Torrent Port' description='Forwarded port used for incoming torrent connections. 0 automatically finds an open unused port. Change this to a specific port if you forwarded manually, or if you use a VPN'>
  <Input type='number' inputmode='numeric' pattern='[0-9]*' min='0' max='65536' bind:value={$settings.torrentPort} {id} class='w-32 shrink-0' />
</SettingCard>
<SettingCard let:id title='DHT Port' description='Port used for DHT connections. 0 is automatic.'>
  <Input type='number' inputmode='numeric' pattern='[0-9]*' min='0' max='65536' bind:value={$settings.dhtPort} {id} class='w-32 shrink-0' />
</SettingCard>
<SettingCard let:id title='Disable DHT' description='Disables Distributed Hash Tables for use in private trackers to improve privacy. Might greatly reduce the amount of discovered peers.'>
  <Switch {id} bind:checked={$settings.torrentDHT} />
</SettingCard>
<SettingCard let:id title='Disable PeX' description='Disables Peer Exchange for use in private trackers to improve privacy. Might greatly reduce the amount of discovered peers.'>
  <Switch {id} bind:checked={$settings.torrentPeX} />
</SettingCard>

<div class='font-weight-bold text-xl font-bold'>NZB Client Settings</div>
<UnsupportedNotice title='NZB/Usenet support is not implemented yet' detail='These settings are stored but have no effect until the NZB backend lands.' />
<fieldset class='space-y-3 border-0 p-0 m-0 min-w-0' disabled>
  <SettingCard let:id title='Provider Domain' description='The domain of your NZB provider, without the protocol. For example, if your provider is accessed at https://news.example.com, just enter news.example.com here.'>
    <Input type='url' bind:value={$settings.nzbDomain} {id} placeholder='news.example.com' class='w-80 shrink-0' />
  </SettingCard>
  <SettingCard let:id title='Provider Login' description='The Login/Username for your NZB provider.'>
    <Input type='text' bind:value={$settings.nzbLogin} {id} placeholder='admin' class='w-80 shrink-0' />
  </SettingCard>
  <SettingCard let:id title='Provider Password' description='The Password for your NZB provider. This is stored in plaintext in the settings file, so be aware of that.'>
    <Input type='password' bind:value={$settings.nzbPassword} {id} placeholder='admin1' class='w-80 shrink-0' />
  </SettingCard>
  <SettingCard let:id title='Connection Port' description='The port used to connect to your NZB provider. 119 is the default for NNTP.'>
    <Input type='number' inputmode='numeric' pattern='[0-9]*' step='1' bind:value={$settings.nzbPort} {id} placeholder='119' class='w-32 shrink-0' />
  </SettingCard>
  <SettingCard let:id title='Connection Pool Size' description={'The number of simultaneous connections to use for downloading from your NZB provider. Higher values might increase download speeds but can cause issues with some providers if set too high.\n\nThis is shared between extension, so if you have multiple NZB extensions configured they will share the same pool of connections.'}>
    <Input type='number' inputmode='numeric' pattern='[0-9]*' step='1' bind:value={$settings.nzbPoolSize} {id} placeholder='5' class='w-32 shrink-0' />
  </SettingCard>
</fieldset>
