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

  type $$Props = Props & { label?: string }
  export let href: string | null | undefined = undefined

  // short text revealed under the icon on hover and keyboard focus
  export let label: string | undefined = undefined

  let className: $$Props['class'] = undefined
  export { className as class }

  // Buttons without a link (e.g. notifications) never match a route.
  $: isActive = !!href && $page.route.id?.startsWith(href.slice(2))
</script>

<Button variant='ghost' {href} class={cn(className, 'px-2 w-10 relative md:pl-4 md:w-12 md:rounded-l-none md:rounded-r-xl duration-200 text-foreground', label && 'group/nav md:h-11')} {...$$restProps}>
  {#if isActive}
    <div class='bg-foreground/10 border-foreground/10 absolute inset-0 rounded-xl md:rounded-l-none md:rounded-r-xl border shadow-[inset_0_1px_0_0_color-mix(in_srgb,white_12%,transparent)]' in:send={{ key }} out:receive={{ key }} />
  {/if}
  {#if label}
    <span class='contents md:flex md:transition-[translate] md:duration-200 md:group-hover/nav:-translate-y-1.5 md:group-focus-visible/nav:-translate-y-1.5'>
      <slot />
    </span>
    <span class='pointer-events-none hidden md:block absolute inset-x-0 bottom-0.5 text-center text-[9px] font-medium leading-none opacity-0 translate-y-1 transition-[opacity,translate] duration-200 group-hover/nav:opacity-80 group-hover/nav:translate-y-0 group-focus-visible/nav:opacity-80 group-focus-visible/nav:translate-y-0' aria-hidden='true'>{label}</span>
  {:else}
    <slot />
  {/if}
</Button>
