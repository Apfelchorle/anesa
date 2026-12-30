<script lang='ts'>
  import { Select as SelectPrimitive } from 'bits-ui'
  import CaretSort from 'svelte-radix/CaretSort.svelte'

  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  type $$Props = SelectPrimitive.TriggerProps
  type $$Events = SelectPrimitive.TriggerEvents

  let className: $$Props['class'] = ''
  export { className as class }

  $: modern = !$settings.legacyUI

  function prevent (e: CustomEvent) {
    e.preventDefault()
    e.stopPropagation()
  }
</script>

{#if modern}
  <div class='relative isolate w-full rounded-xl'>
    <GlassBackdrop />
    <SelectPrimitive.Trigger
      class={cn(
        'relative z-[1] placeholder:text-muted-foreground flex h-10 w-full items-center justify-between whitespace-nowrap rounded-xl border-0 bg-transparent px-3 py-2 text-sm shadow-none transition-[border-color,box-shadow,background-color] duration-200 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring/50 aria-[invalid]:border-destructive disabled:cursor-not-allowed disabled:opacity-50 [&>span]:line-clamp-1',
        className
      )}
      {...$$restProps}
      on:keydown={prevent}
    >
      <slot />
      <div>
        <CaretSort class='h-4 w-4 opacity-50' />
      </div>
    </SelectPrimitive.Trigger>
  </div>
{:else}
  <SelectPrimitive.Trigger
    class={cn(
      'glass-inset placeholder:text-muted-foreground flex h-10 w-full items-center justify-between whitespace-nowrap rounded-xl px-3 py-2 text-sm transition-[border-color,box-shadow,background-color] duration-200 focus-visible:border-ring/40 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring/50 aria-[invalid]:border-destructive disabled:cursor-not-allowed disabled:opacity-50 [&>span]:line-clamp-1',
      className
    )}
    {...$$restProps}
    on:keydown={prevent}
  >
    <slot />
    <div>
      <CaretSort class='h-4 w-4 opacity-50' />
    </div>
  </SelectPrimitive.Trigger>
{/if}
