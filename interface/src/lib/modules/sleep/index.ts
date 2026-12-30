import { derived } from 'svelte/store'
import { toast } from 'svelte-sonner'

import { createSleepMachine } from './machine'

import { page } from '#lib/app-state'
import { activeDisplay } from '#lib/components/ui/player/castplayer.svelte'
import { isPlaying } from '#lib/modules/idle'
import native from '#lib/modules/native'
import { playerLoading } from '#lib/modules/playerLoading'
import { settings } from '#lib/modules/settings'
import { server } from '#lib/modules/torrent'

const DELAY = 60 * 60 * 1000

export function startSleepMode () {
  const machine = createSleepMachine({
    delay: DELAY,
    onSleep () {
      document.documentElement.classList.add('asleep')
      if (globalThis.Notification?.permission === 'granted') {
        const notification = new Notification('Anesa is asleep', { body: 'Downloads are slowed until you come back.' })
        notification.onclick = () => window.focus()
      }
      native.setSleepMode?.(true).catch(console.error)
    },
    onWake () {
      document.documentElement.classList.remove('asleep')
      native.setSleepMode?.(false).catch(console.error)
      toast.info('Sleep mode ended', { description: 'Download speeds are back to normal.' })
    }
  })

  // an external player cannot report whether it is playing, so an open one counts as playing
  const playing = derived(
    [isPlaying, activeDisplay, playerLoading, settings, server.hasActive],
    ([$isPlaying, $activeDisplay, $playerLoading, $settings, $hasActive]) => $isPlaying || !!$activeDisplay || !!$playerLoading || ($settings.enableExternal && $hasActive)
  )

  machine.update({ focused: document.hasFocus() })
  let tab: string | undefined
  const unsubscribe = [
    playing.subscribe(playing => machine.update({ playing })),
    settings.subscribe(({ sleepMode }) => machine.update({ enabled: sleepMode })),
    page.subscribe(({ url }) => {
      const next = url.href
      if (tab !== undefined && tab !== next) machine.activity()
      tab = next
    })
  ]

  const ctrl = new AbortController()
  const options = { signal: ctrl.signal, passive: true }
  window.addEventListener('focus', () => machine.update({ focused: true }), options)
  window.addEventListener('blur', () => machine.update({ focused: false }), options)
  for (const event of ['pointermove', 'pointerdown', 'keydown', 'wheel'] as const) {
    window.addEventListener(event, () => {
      // while focused nothing is counting, so there is nothing to reset
      if (!document.hasFocus()) machine.activity()
    }, options)
  }

  return () => {
    ctrl.abort()
    unsubscribe.forEach(stop => stop())
    machine.destroy()
  }
}
