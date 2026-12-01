<script lang='ts'>
  import { Avatar as AvatarPrimitive } from 'bits-ui'
  import { onDestroy } from 'svelte'

  import { isAniListImage, resolveImage } from '#lib/modules/images'
  import { cn } from '#lib/utils'

  type $$Props = AvatarPrimitive.ImageProps & { alt: string | undefined | null, src: string | undefined | null }

  let className: $$Props['class'] = undefined
  export let src: $$Props['src']
  export let alt: $$Props['alt']
  export { className as class }

  let displaySrc: $$Props['src'] = src
  let attemptedProxy = false
  let request = 0

  $: sync(src)

  function sync (value: $$Props['src']) {
    request++
    attemptedProxy = false
    displaySrc = value
  }

  async function handleError () {
    // The webview always tries the original URL first. Only retry through the
    // app proxy when that direct request fails.
    if (attemptedProxy) return
    if (typeof src !== 'string' || !isAniListImage(src)) return
    attemptedProxy = true
    const current = request
    const image = await resolveImage(src)
    if (current !== request) return
    if (image && image !== src) displaySrc = image
  }

  onDestroy(() => { request++ })
</script>

<AvatarPrimitive.Image src={displaySrc} {alt} asChild let:builder>
  <img
    use:builder.action
    {...builder}
    {alt}
    on:error={handleError}
    class={cn('aspect-square size-full object-cover', className)}
    {...$$restProps}
  />
</AvatarPrimitive.Image>
