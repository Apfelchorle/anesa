<script lang='ts' context='module'>
  import { cubicInOut } from 'svelte/easing'
  import { crossfade } from 'svelte/transition'

  const [send, receive] = crossfade({
    duration: 150,
    easing: cubicInOut
  })

  const key = 'active-sidebar-tab'
</script>

<script lang='ts'>
  import { page } from '#lib/app-state'
  import { Button, type Props } from '#lib/components/ui/button'
  import { cn } from '#lib/utils'

  type $$Props = Props
  export let href: string | null | undefined = undefined

  let className: $$Props['class'] = undefined
  export { className as class }

  // Buttons without a link (e.g. notifications) never match a route.
  $: isActive = !!href && $page.route.id?.startsWith(href.slice(2))
</script>

<Button variant='ghost' {href} class={cn(className, 'px-2 w-10 relative md:pl-4 md:w-12 md:rounded-l-none md:rounded-r-xl duration-200 text-foreground')} {...$$restProps}>
  {#if isActive}
    <div class='bg-foreground/10 border-foreground/10 absolute inset-0 rounded-xl md:rounded-l-none md:rounded-r-xl border shadow-[inset_0_1px_0_0_color-mix(in_srgb,white_12%,transparent)]' in:send={{ key }} out:receive={{ key }} />
  {/if}
  <slot />
</Button>
