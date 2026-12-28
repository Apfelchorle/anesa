<script lang='ts'>
  // Bridge to the upstream React switch in #lib/liquid-glass (copied unchanged, MIT).
  import { createElement } from 'react'
  import { createRoot, type Root } from 'react-dom/client'
  import { onMount } from 'svelte'

  import { Switch } from '#lib/liquid-glass/controls/Switch'
  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  let className: string | undefined = undefined
  export let checked: boolean | undefined = undefined
  export let disabled: boolean | undefined = undefined
  export let id: string | undefined = undefined
  export let hideState = false
  export let onCheckedChange: ((value: boolean) => void) | undefined = undefined
  export { className as class }

  let host: HTMLSpanElement
  let root: Root | undefined

  function render (..._deps: unknown[]) {
    root?.render(createElement(Switch, {
      checked: !!checked,
      disabled: !!disabled,
      onChange: (value: boolean) => {
        checked = value
        onCheckedChange?.(value)
      },
      label: '',
      theme: $settings.theme === 'light' ? 'light' : 'dark',
      size: 'sm'
    }))
  }

  // Upstream generates its own id, so point external <label for> at the button here.
  function syncId () {
    const button = host.querySelector('button')
    if (button && id && button.id !== id) button.id = id
  }

  onMount(() => {
    const observer = new MutationObserver(syncId)
    observer.observe(host, { childList: true, subtree: true, attributes: true, attributeFilter: ['id'] })
    root = createRoot(host)
    render()
    return () => {
      observer.disconnect()
      const old = root
      root = undefined
      queueMicrotask(() => old?.unmount())
    }
  })

  $: render(checked, disabled, $settings.theme)
</script>

<span class={cn(className, 'flex items-center space-x-2')}>
  <span bind:this={host} class='inline-flex h-[22px] shrink-0' />
  {#if !hideState}
    <span class='leading-4 text-xs w-4'>
      {checked ? 'On' : 'Off'}
    </span>
  {/if}
</span>
