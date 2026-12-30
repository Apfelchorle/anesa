<script lang='ts'>
  import Glass from '../liquid-glass/Glass.svelte'

  import type { InputEvents } from './index.js'
  import type { HTMLInputAttributes } from 'svelte/elements'

  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  type $$Props = HTMLInputAttributes
  type $$Events = InputEvents

  let className: $$Props['class'] = ''
  export let value: $$Props['value'] = ''
  export { className as class }

  // Workaround for https://github.com/sveltejs/svelte/issues/9305
  // Fixed in Svelte 5, but not backported to 4.x.
  export let readonly: $$Props['readonly'] = false

  $: modern = !$settings.legacyUI

  const fieldClass = 'h-full min-w-0 flex-1 border-0 bg-transparent p-0 text-inherit shadow-none outline-hidden placeholder:text-muted-foreground disabled:cursor-not-allowed file:border-0 file:bg-transparent file:text-sm file:font-medium'
</script>

{#if modern}
  <Glass
    as='div'
    class={cn(
      'relative isolate flex h-10 w-full rounded-xl px-3 py-1 text-sm transition-[border-color,box-shadow,background-color] duration-200 focus-within:border-ring/40 focus-within:ring-2 focus-within:ring-ring/50 has-[:disabled]:cursor-not-allowed has-[:disabled]:opacity-50',
      className
    )}>
    <input
      class={fieldClass}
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
  </Glass>
{:else}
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
{/if}
