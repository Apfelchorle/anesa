<script lang='ts'>
  import ChevronDown from '@lucide/svelte/icons/chevron-down'
  import RefreshCw from '@lucide/svelte/icons/refresh-cw'
  import ShieldCheck from '@lucide/svelte/icons/shield-check'
  import { onMount } from 'svelte'

  import type { TorrentSecurityReport, TorrentSecurityStatus } from '#lib/modules/torrent-security'

  import SettingCard from '#lib/components/SettingCard.svelte'
  import { Button } from '#lib/components/ui/button'
  import { SingleCombo } from '#lib/components/ui/combobox'
  import { Input } from '#lib/components/ui/input'
  import Glass from '#lib/components/ui/liquid-glass/Glass.svelte'
  import GlassCard from '#lib/components/ui/liquid-glass/GlassCard.svelte'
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

  const remoteAccessOptions = {
    off: 'Off',
    local: 'This Network',
    localAndRemote: 'Any Network'
  } as const
</script>

<div class='space-y-2'>
  <h3 class='text-xl font-bold'>Security</h3>
  <p class='text-sm text-muted-foreground'>Engine posture checks, DNS privacy, peer privacy and remote access.</p>
</div>

<SettingCard let:id title='Torrent Security Scan' description='Checks the running torrent engine and network posture (DHT, PeX, LSD, DoH, public IP, port, NAT mapping, and remote access). Turning this off hides the report, stops automatic scans, and skips public-IP lookups. It never blocks or changes torrents.'>
  <Switch {id} bind:checked={$settings.torrentSecurityScan} />
</SettingCard>
{#if $settings.torrentSecurityScan}
  <GlassCard class='rounded-2xl' contentClass='p-4 md:p-5 space-y-3'>
    <div class='flex flex-wrap items-center justify-between gap-3'>
      <div class='flex items-center gap-3 min-w-0'>
        <Glass as='div' class='flex size-10 shrink-0 items-center justify-center rounded-xl'>
          <ShieldCheck class='size-5 text-primary' aria-hidden='true' />
        </Glass>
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
        <RefreshCw class={cn('size-3.5', securityLoading && 'motion-safe:animate-spin')} aria-hidden='true' />
        {securityLoading ? 'Scanning…' : 'Scan again'}
      </Button>
    </div>

    {#if securityError && !securityReport}
      <Glass as='div' class='flex items-center justify-between gap-3 rounded-xl px-3 py-2.5 text-xs'>
        <span class='text-destructive'>{securityError}</span>
        <Button size='xs' variant='outline' on:click={() => runSecurityScan()} disabled={securityLoading}>Retry</Button>
      </Glass>
    {/if}

    {#if securityLoading && !securityReport}
      <Glass as='div' class='rounded-xl px-3 py-3 text-xs text-muted-foreground'>Running engine and network checks with short timeouts…</Glass>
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
              class='flex min-h-12 w-full items-center gap-2.5 rounded-xl px-3 py-2.5 text-left'
              aria-expanded={open}
              aria-controls={`security-finding-${finding.id}`}
              on:click={() => toggleFinding(finding.id)}
            >
              <span class={cn('security-badge shrink-0 rounded-lg px-2 py-0.5 text-[10px] font-bold uppercase tracking-wide', `security-status-${finding.status}`)}>
                {securityStatusLabels[finding.status]}
              </span>
              <span class='min-w-0 truncate text-sm font-semibold'>{finding.title}</span>
              <span class='ml-auto min-w-0 max-w-[42%] truncate text-right font-mono text-[11px] text-muted-foreground'>{finding.value}</span>
              <ChevronDown class={cn('size-4 shrink-0 text-muted-foreground transition-transform duration-200', open && 'rotate-180')} aria-hidden='true' />
            </button>
            {#if open}
              <div id={`security-finding-${finding.id}`} class='px-3 pb-3 text-xs leading-relaxed text-muted-foreground'>
                {finding.explanation}
              </div>
            {/if}
          </div>
        {/each}
      </div>
    {/if}
  </GlassCard>
{/if}

{#if !SUPPORTS.isIOS}
  <div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>DNS Privacy</div>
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

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Peer Privacy</div>
<SettingCard let:id title='Disable DHT' description='Disables Distributed Hash Tables for use in private trackers to improve privacy. Might greatly reduce the amount of discovered peers.'>
  <Switch {id} bind:checked={$settings.torrentDHT} />
</SettingCard>
<SettingCard let:id title='Disable PeX' description='Disables Peer Exchange for use in private trackers to improve privacy. Might greatly reduce the amount of discovered peers.'>
  <Switch {id} bind:checked={$settings.torrentPeX} />
</SettingCard>

<div class='pt-2 text-sm font-bold uppercase tracking-wide text-muted-foreground'>Remote Access</div>
<SettingCard title='Remote Access' description='Lets other devices control this torrent client. This network works only on your LAN. Any network also works over the internet and could be insecure.' let:id>
  <SingleCombo bind:value={$settings.remoteAccess} items={remoteAccessOptions} {id} class='w-48 shrink-0' />
</SettingCard>
