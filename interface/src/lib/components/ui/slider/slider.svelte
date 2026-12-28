<script lang='ts'>
  import { Slider as SliderPrimitive } from 'bits-ui'

  import { cn } from '#lib/utils'

  type $$Props = SliderPrimitive.Props

  let className: $$Props['class'] = undefined
  export let value: $$Props['value'] = [0]
  export { className as class }

  let wrapper: HTMLDivElement

  function capture (e: PointerEvent) {
    wrapper.setPointerCapture(e.pointerId)
  }
  function release (e: PointerEvent) {
    wrapper.releasePointerCapture(e.pointerId)
  }
</script>

<div class='contents' on:pointerup on:pointerdown={capture} on:pointerup={release} on:pointercancel={release} bind:this={wrapper} on:keyup on:keydown>
  <SliderPrimitive.Root
    bind:value
    class={cn('relative flex w-full touch-none select-none items-center', className)}
    {...$$restProps}
    let:thumbs
  >
    <span class='bg-foreground/15 relative h-1.5 w-full grow overflow-hidden rounded-full shadow-[inset_0_1px_2px_rgb(0_0_0_/_0.35)]'>
      <SliderPrimitive.Range class='bg-primary absolute h-full' />
    </span>

    {#each thumbs as thumb (thumb)}
      <SliderPrimitive.Thumb
        {thumb}
        class='border-foreground/20 bg-background focus-visible:ring-ring block size-4 rounded-full border shadow-[0_2px_6px_rgb(0_0_0_/_0.4)] transition-[transform,box-shadow] duration-150 motion-safe:hover:scale-110 motion-safe:active:scale-95 focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring/60 focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50'
      />
    {/each}
  </SliderPrimitive.Root>
</div>
