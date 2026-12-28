<script lang='ts'>
  // Bridge to the upstream React slider in #lib/liquid-glass (copied unchanged, MIT).
  import { createElement } from 'react'

  import { react } from '#lib/liquid-glass/bridge'
  import { RangeSlider } from '#lib/liquid-glass/controls/RangeSlider'
  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  let className: string | undefined = undefined
  export let value: number[] = [0]
  export let min = 0
  export let max = 100
  export let step = 1
  export let id: string | undefined = undefined
  export { className as class }

  $: element = createElement(RangeSlider, {
    value: value[0],
    min,
    max,
    step,
    onChange: (next: number) => { value = [next] },
    label: '',
    showValue: false,
    theme: $settings.theme === 'light' ? 'light' : 'dark'
  })
</script>

<div
  class={cn('flex w-full items-center', className)}
  use:react={{ element, target: 'input[type=range]', attrs: { id, 'aria-label': $$restProps['aria-label'] } }}
  on:pointerup
  on:keyup
  on:keydown />
