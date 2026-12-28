// Mounts a React element inside Svelte markup. `attrs` are copied onto the real control,
// because upstream generates its own ids and takes no aria attributes.
import { createRoot } from 'react-dom/client'

import type { ReactElement } from 'react'

export interface BridgeParams {
  element: ReactElement
  target: string
  attrs: Record<string, string | undefined>
}

export function react (node: HTMLElement, params: BridgeParams) {
  const root = createRoot(node)
  function sync () {
    const el = node.querySelector(params.target)
    if (!el) return
    for (const [key, value] of Object.entries(params.attrs)) {
      if (value && el.getAttribute(key) !== value) el.setAttribute(key, value)
    }
  }
  const observer = new MutationObserver(sync)
  observer.observe(node, { childList: true, subtree: true, attributes: true })
  root.render(params.element)

  return {
    update (next: BridgeParams) {
      params = next
      root.render(params.element)
      sync()
    },
    destroy () {
      observer.disconnect()
      queueMicrotask(() => root.unmount())
    }
  }
}
