<script lang='ts'>
  import { Overlay as DialogOverlay } from '../dialog/index.js'

  import { cn } from '#lib/utils'

  let className: string | undefined = undefined
  export { className as class }
</script>

<DialogOverlay
  class={cn(className)}
  {...$$restProps}
>
  <slot />
</DialogOverlay>
