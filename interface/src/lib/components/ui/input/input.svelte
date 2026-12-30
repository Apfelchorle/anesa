<script lang='ts'>
  import type { InputEvents } from './index.js'
  import type { HTMLInputAttributes } from 'svelte/elements'

  import { cn } from '#lib/utils'

  type $$Props = HTMLInputAttributes
  type $$Events = InputEvents

  let className: $$Props['class'] = ''
  export let value: $$Props['value'] = ''
  export { className as class }

  // Workaround for https://github.com/sveltejs/svelte/issues/9305
  // Fixed in Svelte 5, but not backported to 4.x.
  export let readonly: $$Props['readonly'] = false
</script>

<input
  class={cn(
    'glass-inset placeholder:text-muted-foreground flex h-10 w-full rounded-xl px-3 py-1 text-sm transition-[border-color,box-shadow,background-color] duration-200 focus-visible:border-ring/40 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50 file:border-0 file:bg-transparent file:text-sm file:font-medium',
    className
  )}
  bind:value
  {readonly}
  on:blur
  on:change
  on:click
  on:focus
  on:focusin
  on:focusout
  on:keydown
  on:keypress
  on:keyup
  on:mouseover
  on:mouseenter
  on:mouseleave
  on:mousemove
  on:paste
  on:input
  on:wheel|passive
  {...$$restProps}
/>
