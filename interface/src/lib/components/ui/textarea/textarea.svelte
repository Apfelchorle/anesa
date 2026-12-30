<script lang='ts'>
  import type { TextareaEvents } from './index.js'
  import type { HTMLTextareaAttributes } from 'svelte/elements'

  import { cn } from '#lib/utils'

  type $$Props = HTMLTextareaAttributes
  type $$Events = TextareaEvents

  let className: $$Props['class'] = ''
  export let value: $$Props['value'] = ''
  export { className as class }

  // Workaround for https://github.com/sveltejs/svelte/issues/9305
  // Fixed in Svelte 5, but not backported to 4.x.
  export let readonly: $$Props['readonly'] = false
</script>

<textarea
  class={cn(
    'border border-foreground/10 bg-foreground/[0.04] placeholder:text-muted-foreground flex min-h-[60px] w-full rounded-xl px-3 py-2 text-sm transition-[border-color,box-shadow,background-color] duration-200 focus-visible:border-ring/40 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring/50 disabled:cursor-not-allowed disabled:opacity-50',
    className
  )}
  bind:value
  {readonly}
  on:blur
  on:change
  on:click
  on:focus
  on:keydown
  on:keypress
  on:keyup
  on:mouseover
  on:mouseenter
  on:mouseleave
  on:paste
  on:input
  {...$$restProps}
/>
