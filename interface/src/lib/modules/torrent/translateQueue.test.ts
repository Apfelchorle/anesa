import { describe, expect, it, vi } from 'vitest'

import { createQueue, parseRetryAfter, TranslateError } from './translateQueue'

function fakeClock () {
  let time = 0
  const waits: number[] = []
  return {
    waits,
    now: () => time,
    sleep: async (ms: number) => { waits.push(ms); time += ms },
    random: () => 0
  }
}

describe('translation queue', () => {
  it('spaces requests and runs identical ones once', async () => {
    const clock = fakeClock()
    const queue = createQueue({ ...clock, spacing: 100 })
    const task = vi.fn(async () => 'a')
    await Promise.all([queue('x', task), queue('x', task), queue('y', task)])
    expect(task).toHaveBeenCalledTimes(2)
    expect(clock.waits).toEqual([100])
  })

  it('obeys Retry-After and backs off', async () => {
    const clock = fakeClock()
    const queue = createQueue({ ...clock, baseDelay: 1000, threshold: 10 })
    const task = vi.fn<() => Promise<string>>()
      .mockRejectedValueOnce(new TranslateError(429, 30_000))
      .mockRejectedValueOnce('Translation failed: 503')
      .mockResolvedValue('ok')
    await expect(queue('x', task)).resolves.toBe('ok')
    expect(clock.waits).toEqual([30_000, 2000])
  })

  it('cools down once after repeated failures', async () => {
    const clock = fakeClock()
    const onCooldown = vi.fn()
    const queue = createQueue({ ...clock, threshold: 2, cooldown: 500_000, retries: 3, onCooldown })
    await expect(queue('x', async () => { throw new TranslateError(429) })).rejects.toThrow('429')
    expect(onCooldown).toHaveBeenCalledTimes(1)
    await queue('y', async () => 'ok')
    expect(clock.waits.at(-1)).toBe(500_000)
  })

  it('does not retry a bad request', async () => {
    const task = vi.fn(async () => { throw new TranslateError(400) })
    await expect(createQueue(fakeClock())('x', task)).rejects.toThrow('400')
    expect(task).toHaveBeenCalledTimes(1)
  })

  it('reads both forms of Retry-After', () => {
    expect(parseRetryAfter('5')).toBe(5000)
    expect(parseRetryAfter(new Date(10_000).toUTCString(), 0)).toBe(10_000)
  })
})
