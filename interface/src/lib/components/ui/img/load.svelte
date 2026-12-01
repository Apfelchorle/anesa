<script lang='ts'>
  import { onDestroy } from 'svelte'

  import type { HTMLImgAttributes } from 'svelte/elements'

  import { isAniListImage, resolveImage } from '#lib/modules/images'
  import SUPPORTS from '#lib/modules/settings/supports'
  import { cn } from '#lib/utils'

  type $$Props = HTMLImgAttributes & { color?: string | null | undefined }

  export let src: $$Props['src'] = ''
  export let alt: $$Props['alt'] = ''
  let className: $$Props['class'] = ''
  export { className as class }

  export let color: string | null | undefined = 'transparent'

  let ready = false
  let displaySrc: $$Props['src'] = src
  let attemptedProxy = false
  let request = 0

  $: sync(src)

  function sync (value: $$Props['src']) {
    request++
    attemptedProxy = false
    displaySrc = value
  }

  async function test (e: Event & { currentTarget: EventTarget & Element }) {
    const target = e.currentTarget as HTMLImageElement
    await target.decode()
    ready = true
  }

  async function handleError () {
    // The webview always tries the original URL first. Only retry through the
    // app proxy when that direct request fails.
    if (attemptedProxy) return
    if (typeof src !== 'string' || !isAniListImage(src)) return
    attemptedProxy = true
    const current = request
    displaySrc = undefined
    const image = await resolveImage(src)
    if (current !== request) return
    if (image && image !== src) displaySrc = image
  }

  onDestroy(() => { request++ })
</script>

<div style:background={color ?? '#1890ff'} class={cn('overflow-clip', className)}>
  {#if displaySrc}
    <img src={displaySrc} {alt} on:load on:load={test} on:error={handleError} class={cn(className, 'duration-300', SUPPORTS.isUnderPowered ? 'transition-opacity load-in-no-blur' : 'transition-[opacity,filter] load-in', !ready && 'opacity-0 blur-none')} decoding='async' loading='lazy' style:background={color ?? '#1890ff'} />
  {/if}
</div>

<style>
  @keyframes load-in {
    from {
      opacity: 0;
      filter: blur(6px);
    }
    to {
      filter: blur(0);
    }
  }

  @keyframes load-in-no-blur {
    from {
      opacity: 0;
    }
  }

  .load-in {
    animation: load-in 0.3s ease-out 0s 1;
  }

  .load-in-no-blur {
    animation: load-in-no-blur 0.3s ease-out 0s 1;
  }
</style>
