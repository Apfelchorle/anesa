// Decides when the app sleeps. Event driven: one deadline is scheduled, nothing polls.

export interface SleepConditions {
  enabled: boolean
  focused: boolean
  playing: boolean
}

export interface SleepOptions {
  delay: number
  onSleep: () => void
  onWake: () => void
  now?: () => number
  /** Returns a function which cancels the scheduled call. */
  schedule?: (fn: () => void, ms: number) => () => void
}

export function createSleepMachine ({
  delay,
  onSleep,
  onWake,
  now = Date.now,
  schedule = (fn: () => void, ms: number) => {
    const timer = setTimeout(fn, ms)
    return () => clearTimeout(timer)
  }
}: SleepOptions) {
  let conditions: SleepConditions = { enabled: false, focused: true, playing: false }
  let since: number | null = null
  let cancel: (() => void) | undefined
  let asleep = false

  const eligible = () => conditions.enabled && !conditions.focused && !conditions.playing

  function reset () {
    cancel?.()
    cancel = undefined
    since = null
    if (asleep) {
      asleep = false
      onWake()
    }
  }

  function arm () {
    if (!eligible() || asleep || since !== null) return
    since = now()
    wait(delay)
  }

  function wait (ms: number) {
    cancel = schedule(() => {
      if (since === null || !eligible()) return
      const left = since + delay - now()
      // throttled or early timers are simply scheduled again
      if (left > 0) return wait(left)
      asleep = true
      onSleep()
    }, ms)
  }

  return {
    update (next: Partial<SleepConditions>) {
      conditions = { ...conditions, ...next }
      if (eligible()) arm()
      else reset()
    },
    /** The user did something: start counting again. */
    activity () {
      reset()
      arm()
    },
    destroy: reset
  }
}
