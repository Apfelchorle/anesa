<script lang='ts'>
  import { getContext } from 'svelte'
  import { get } from 'svelte/store'
  import Cross2 from 'svelte-radix/Cross2.svelte'

  import { DIALOG_KEY, type DialogContext } from './dialog-context.js'

  import * as Dialog from './index.js'

  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'

  import type { HTMLAttributes } from 'svelte/elements'

  import { cn, flyAndScale } from '#lib/utils'

  type $$Props = HTMLAttributes<HTMLDivElement> & {
    class?: string
    hideClose?: boolean
  }

  const api = getContext<DialogContext>(DIALOG_KEY)

  const focusableSelector = 'a[href], button:not([disabled]), textarea:not([disabled]), input:not([disabled]), select:not([disabled]), [tabindex]:not([tabindex="-1"])'

  function getFocusable (root: HTMLElement) {
    return [...root.querySelectorAll<HTMLElement>(focusableSelector)].filter((element) => {
      if (element.getAttribute('aria-hidden') === 'true') return false
      if (element.closest('[inert]')) return false
      if (element.tabIndex < 0) return false
      const rect = element.getBoundingClientRect()
      return rect.width > 0 || rect.height > 0
    })
  }

  function focusTrap (node: HTMLElement) {
    const previous = document.activeElement instanceof HTMLElement ? document.activeElement : null
    if (!node.hasAttribute('tabindex')) node.setAttribute('tabindex', '-1')

    const frame = requestAnimationFrame(() => {
      const target = getFocusable(node)[0] ?? node
      target.focus({ preventScroll: true })
    })

    function handleKeydown (event: KeyboardEvent) {
      if (event.key === 'Escape') {
        if (event.defaultPrevented) return
        event.preventDefault()
        event.stopPropagation()
        get(api).closeDialog()
        return
      }
      if (event.key !== 'Tab') return

      const focusable = getFocusable(node)
      if (!focusable.length) {
        event.preventDefault()
        node.focus()
        return
      }

      const first = focusable[0]!
      const last = focusable[focusable.length - 1]!
      const active = document.activeElement

      if (event.shiftKey) {
        if (active === first || !node.contains(active)) {
          event.preventDefault()
          last.focus()
        }
      } else if (active === last || !node.contains(active)) {
        event.preventDefault()
        first.focus()
      }
    }

    function handleFocusIn (event: FocusEvent) {
      if (event.target instanceof Node && !node.contains(event.target)) {
        const target = getFocusable(node)[0] ?? node
        target.focus({ preventScroll: true })
      }
    }

    node.addEventListener('keydown', handleKeydown)
    document.addEventListener('focusin', handleFocusIn)

    return {
      destroy () {
        cancelAnimationFrame(frame)
        node.removeEventListener('keydown', handleKeydown)
        document.removeEventListener('focusin', handleFocusIn)
        queueMicrotask(() => {
          if (previous?.isConnected && (document.activeElement === document.body || document.activeElement === null)) {
            previous.focus({ preventScroll: true })
          }
        })
      }
    }
  }

  let className: $$Props['class'] = ''
  export { className as class }
  export let hideClose = false
</script>

<Dialog.Portal>
  <Dialog.Overlay />
  <div
    use:focusTrap
    transition:flyAndScale={{
      duration: 200,
      // Tailwind v4 centers this element with the `translate` property. The
      // transition must not add another translate on top of it.
      base: ''
    }}
    class={cn(
      'isolate text-popover-foreground absolute left-[50%] top-[50%] z-50 grid w-full max-w-lg translate-x-[-50%] translate-y-[-50%] gap-4 rounded-2xl p-6 md:w-full',
      className
    )}
    {...$$restProps}
  >
    <GlassBackdrop className='bg-popover/80' />
    <slot />
    {#if !hideClose}
      <Dialog.Close
        class='ring-offset-background focus:ring-ring data-[state=open]:bg-foreground/10 data-[state=open]:text-foreground absolute right-4 top-4 flex size-8 items-center justify-center rounded-full transition-colors hover:bg-foreground/10 focus:outline-hidden focus:ring-2 focus:ring-offset-2 disabled:pointer-events-none'
      >
        <Cross2 class='size-4' />
        <span class='sr-only'>Close</span>
      </Dialog.Close>
    {/if}
  </div>
</Dialog.Portal>
