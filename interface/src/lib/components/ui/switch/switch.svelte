<script lang='ts'>
  import { Switch as SwitchPrimitive } from 'bits-ui'

  import { cn } from '#lib/utils'

  type $$Props = SwitchPrimitive.Props & {
    hideState?: boolean
  }
  type $$Events = SwitchPrimitive.Events

  let className: $$Props['class'] = undefined
  export let checked: $$Props['checked'] = undefined
  export let hideState = false
  export { className as class }
</script>

<span class={cn(className, 'flex space-x-2')}>
  <SwitchPrimitive.Root
    bind:checked
    class={cn(
      'border-foreground/12 focus-visible:ring-ring focus-visible:ring-offset-background data-[state=checked]:border-primary/40 data-[state=checked]:bg-primary peer inline-flex h-5 w-9 shrink-0 cursor-pointer items-center rounded-full border shadow-[inset_0_1px_2px_rgb(0_0_0_/_0.35)] transition-[background-color,border-color,box-shadow,filter] duration-200 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring/60 focus-visible:ring-offset-2 disabled:cursor-not-allowed disabled:opacity-50',
      className
    )}
    {...$$restProps}
    on:click
    on:keydown
  >
    <SwitchPrimitive.Thumb
      class={cn(
        'switch-thumb bg-background pointer-events-none block size-4 rounded-full shadow-[0_1px_3px_rgb(0_0_0_/_0.45)] ring-0 transition-transform duration-200 ease-out data-[state=checked]:translate-x-4 data-[state=unchecked]:translate-x-0'
      )}
    />
  </SwitchPrimitive.Root>
  {#if !hideState}
    <span class='leading-4 text-xs w-4'>
      {checked ? 'On' : 'Off'}
    </span>
  {/if}
</span>
