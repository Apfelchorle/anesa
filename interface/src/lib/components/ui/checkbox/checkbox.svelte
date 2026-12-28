<script lang='ts'>
  // Bridge to the upstream React checkbox in #lib/liquid-glass (copied unchanged, MIT).
  import { createElement } from 'react'

  import { react } from '#lib/liquid-glass/bridge'
  import { Checkbox } from '#lib/liquid-glass/controls/Checkbox'
  import { keywrap } from '#lib/modules/navigate'
  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  let className: string | undefined = undefined
  export let checked: boolean | 'indeterminate' | undefined = false
  export let disabled: boolean | undefined = undefined
  export let id: string | undefined = undefined
  export { className as class }

  const wr = keywrap(() => {
    checked = !checked
  })

  $: element = createElement(Checkbox, {
    checked: checked === true,
    disabled: !!disabled,
    onChange: (value: boolean) => { checked = value },
    label: '',
    theme: $settings.theme === 'light' ? 'light' : 'dark',
    size: 'sm'
  })
</script>

<span
  class={cn('inline-flex size-[18px] shrink-0', className)}
  use:react={{ element, target: 'button', attrs: { id, 'aria-label': $$restProps['aria-label'] } }}
  on:click
  on:keydown={wr} />
