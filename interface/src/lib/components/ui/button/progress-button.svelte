<script lang='ts'>
  import { Button } from './index.js'

  import type { Props } from './index.js'

  import { cn } from '#lib/utils'

  type $$Props = Props & { duration?: number, autoStart?: boolean, onclick: (event?: MouseEvent) => void, animating?: boolean }

  export let duration = 5000 // timeout duration in ms
  export let autoStart = false
  export let variant: Props['variant'] = 'default'
  export let size: NonNullable<$$Props['size']> = 'xs'
  export let onclick: (event?: MouseEvent) => void

  let className: $$Props['class'] = ''
  export { className as class }

  export let animating = false

  function startAnimation () {
    animating = true
  }

  function stopAnimation () {
    animating = false
  }

  if (autoStart) startAnimation()

  function handleAnimationEnd () {
    animating = false
    onclick()
  }

  function handleClick (event: MouseEvent) {
    stopAnimation()
    onclick(event)
  }
</script>

<Button
  class={cn('relative overflow-hidden', className)}
  {variant}
  {size}
  type='button'
  on:click={handleClick}>
  <slot />
  <div
    class='absolute inset-0 bg-background/20 pointer-events-none translate-x-full'
    class:animate-progress={animating}
    style='animation-duration: {duration}ms;'
    on:animationend={handleAnimationEnd} />
</Button>

<style>
  @keyframes progressBar {
    /* Animate `translate` so the keyframes override the translate-x-full
       utility instead of composing with it under Tailwind v4. */
    from { translate: 0%; }
    to { translate: 100%; }
  }
  .animate-progress {
    animation: progressBar linear forwards;
  }
</style>
