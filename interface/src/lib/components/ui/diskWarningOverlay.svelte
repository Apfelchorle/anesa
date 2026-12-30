<script lang='ts'>
  import CircleAlert from '@lucide/svelte/icons/circle-alert'
  import FolderOpen from '@lucide/svelte/icons/folder-open'

  import { Button } from '#lib/components/ui/button'
  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import { diskWarning, hideDiskWarning } from '#lib/modules/diskSpace'
  import { fastPrettyBytes } from '#lib/utils'
  import { goto } from '$app/navigation'

  function openStorageSettings () {
    hideDiskWarning()
    goto('/#/app/settings/storage')
  }

  const focusableSelector = 'a[href], button:not([disabled]), [tabindex]:not([tabindex="-1"])'

  function modalFocus (node: HTMLElement) {
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null
    if (!node.hasAttribute('tabindex')) node.setAttribute('tabindex', '-1')

    const frame = requestAnimationFrame(() => {
      const target = node.querySelector<HTMLElement>(focusableSelector) ?? node
      target.focus({ preventScroll: true })
    })

    function getFocusable () {
      return [...node.querySelectorAll<HTMLElement>(focusableSelector)]
        .filter(element => element.tabIndex >= 0)
    }

    function handleKeydown (event: KeyboardEvent) {
      if (event.key === 'Escape') {
        event.preventDefault()
        hideDiskWarning()
        return
      }
      if (event.key !== 'Tab') return
      const focusable = getFocusable()
      if (!focusable.length) {
        event.preventDefault()
        node.focus()
        return
      }
      const first = focusable[0]!
      const last = focusable[focusable.length - 1]!
      const active = document.activeElement
      if (event.shiftKey) {
        if (active === first || !node.contains(active)) {
          event.preventDefault()
          last.focus()
        }
      } else if (active === last || !node.contains(active)) {
        event.preventDefault()
        first.focus()
      }
    }

    function handleFocusIn (event: FocusEvent) {
      if (event.target instanceof Node && !node.contains(event.target)) {
        const target = getFocusable()[0] ?? node
        target.focus({ preventScroll: true })
      }
    }

    node.addEventListener('keydown', handleKeydown)
    document.addEventListener('focusin', handleFocusIn)

    return {
      destroy () {
        cancelAnimationFrame(frame)
        node.removeEventListener('keydown', handleKeydown)
        document.removeEventListener('focusin', handleFocusIn)
        queueMicrotask(() => {
          if (previous?.isConnected && (document.activeElement === document.body || document.activeElement === null)) {
            previous.focus({ preventScroll: true })
          }
        })
      }
    }
  }
</script>

{#if $diskWarning !== null}
  <div
    class='fixed inset-0 z-[200] grid place-items-center bg-black/75 p-4 backdrop-blur-sm'
    role='alertdialog'
    aria-modal='true'
    aria-labelledby='disk-warning-title'
    aria-describedby='disk-warning-description'>
    <div
      use:modalFocus
      class='isolate w-full max-w-md overflow-hidden rounded-2xl border border-red-500/45 text-card-foreground shadow-[0_0_70px_-12px_rgba(239,68,68,0.8)]'>
      <GlassBackdrop className='bg-popover/80' />
      <div class='relative z-[1] flex flex-col items-center gap-3 px-6 pt-8 pb-6 text-center'>
        <div class='relative grid size-20 place-items-center rounded-full bg-red-500/15 text-red-500 ring-8 ring-red-500/10'>
          <span class='absolute inset-0 rounded-full bg-red-500/20 motion-safe:animate-ping' aria-hidden='true' />
          <CircleAlert class='relative' size={44} strokeWidth={2.2} aria-hidden='true' />
        </div>
        <h2 id='disk-warning-title' class='text-xl font-extrabold tracking-tight'>Storage critically full</h2>
        <p id='disk-warning-description' class='text-sm text-muted-foreground'>
          Only <span class='font-semibold text-red-400'>{fastPrettyBytes($diskWarning)}</span> is available.
          New torrent downloads and playback are refused until at least 500 MB is free.
        </p>
        <div class='mt-3 flex w-full flex-col gap-2 sm:flex-row'>
          <Button class='flex-1 gap-2' on:click={openStorageSettings}>
            <FolderOpen size={16} aria-hidden='true' />
            Open storage settings
          </Button>
          <Button variant='ghost' on:click={() => hideDiskWarning()}>Dismiss</Button>
        </div>
      </div>
    </div>
  </div>
{/if}
