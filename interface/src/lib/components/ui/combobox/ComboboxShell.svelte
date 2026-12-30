<script lang='ts'>
  import * as Dialog from '#lib/components/ui/dialog'
  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import * as Popover from '#lib/components/ui/popover'
  import { breakpoints, cn, flyAndScale } from '#lib/utils'

  export let open = false
  export let portal = '#root'
  export let forcePopover = false
</script>

{#if $breakpoints.md || forcePopover}
  <Popover.Root bind:open let:ids {portal}>
    <Popover.Trigger asChild let:builder>
      <slot name='trigger' {builder} />
    </Popover.Trigger>
    <Popover.Content class={cn('p-0 border-0 z-[1000]')} sameWidth={true}>
      <slot name='content' triggerId={ids.trigger} isMobile={false} />
    </Popover.Content>
  </Popover.Root>
{:else}
  <Dialog.Root bind:open {portal}>
    <Dialog.Trigger asChild let:builder>
      <slot name='trigger' {builder} />
    </Dialog.Trigger>
    <Dialog.Portal>
      <Dialog.Overlay />
      <div
        transition:flyAndScale={{
          duration: 200,
          // Tailwind v4 centers this element with the `translate` property.
          base: ''
        }}
        class='isolate text-popover-foreground fixed left-[50%] top-[10%] z-50 flex w-full max-w-[clamp(0px,95dvw,30rem)] translate-x-[-50%] flex-col rounded-2xl max-h-[80dvh] overflow-hidden'
      >
        <GlassBackdrop className='bg-popover/80' />
        <div class='relative z-[1] flex max-h-[80dvh] w-full flex-col overflow-hidden'>
          <slot name='content' triggerId='' isMobile={true} />
        </div>
      </div>
    </Dialog.Portal>
  </Dialog.Root>
{/if}
