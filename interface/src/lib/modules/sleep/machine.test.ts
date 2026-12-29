import { describe, expect, it, vi } from 'vitest'

import { createSleepMachine } from './machine'

const HOUR = 3_600_000

function setup () {
  let time = 0
  let pending: { at: number, fn: () => void } | undefined
  const onSleep = vi.fn()
  const onWake = vi.fn()
  const machine = createSleepMachine({
    delay: HOUR,
    onSleep,
    onWake,
    now: () => time,
    schedule: (fn, ms) => {
      const job = { at: time + ms, fn }
      pending = job
      return () => { if (pending === job) pending = undefined }
    }
  })
  const advance = (ms: number) => {
    time += ms
    if (pending && pending.at <= time) {
      const { fn } = pending
      pending = undefined
      fn()
    }
  }
  machine.update({ enabled: true, focused: false })
  return { machine, onSleep, onWake, advance }
}

describe('sleep mode', () => {
  it('sleeps after exactly one quiet hour', () => {
    const { onSleep, advance } = setup()
    advance(HOUR - 1)
    expect(onSleep).not.toHaveBeenCalled()
    advance(1)
    expect(onSleep).toHaveBeenCalledTimes(1)
  })

  it('starts over after activity', () => {
    const { machine, onSleep, advance } = setup()
    advance(HOUR - 1)
    machine.activity()
    advance(HOUR - 1)
    expect(onSleep).not.toHaveBeenCalled()
  })

  it('never sleeps while something plays', () => {
    const { machine, onSleep, advance } = setup()
    machine.update({ playing: true })
    advance(HOUR * 3)
    expect(onSleep).not.toHaveBeenCalled()
  })

  it('wakes on focus', () => {
    const { machine, onWake, advance } = setup()
    advance(HOUR)
    machine.update({ focused: true })
    expect(onWake).toHaveBeenCalledTimes(1)
  })
})
