<script lang='ts'>
  import { cubicInOut } from 'svelte/easing'
  import { crossfade } from 'svelte/transition'

  import { Button } from './ui/button'

  import { page } from '#lib/app-state'
  import { breakpoints, cn } from '#lib/utils'

  let className: string | undefined | null = ''
  export let items: Array<{ href: string, title: string, aliases?: string[] }>
  export { className as class }

  const [send, receive] = crossfade({
    duration: 150,
    easing: cubicInOut
  })

  const key = 'active-settings-tab'

  $: activeRoute = $page.route.id ?? ''
</script>

<nav class={cn('flex flex-col md:flex-row lg:flex-col gap-2 pb-2 sm:pb-0 lg:overflow-y-auto lg:pr-0.5', className)}>
  {#each items as { href, title, aliases }, i (i)}
    {@const active = href.slice(2) === activeRoute || (aliases?.includes(activeRoute) ?? false)}
    <Button
      {href}
      variant='ghost'
      data-sveltekit-reset='false'
      size={$breakpoints.md ? 'default' : 'lg'}
      aria-current={active ? 'page' : undefined}
      class='relative shrink-0 justify-start font-semibold'>
      {#if active}
        <div class='bg-foreground/10 border-foreground/10 absolute inset-0 rounded-xl border shadow-[inset_0_1px_0_0_color-mix(in_srgb,white_12%,transparent)]' in:send={{ key }} out:receive={{ key }} />
      {/if}
      <div class='relative transition-colors duration-200'>
        {title}
      </div>
    </Button>
  {/each}
</nav>
