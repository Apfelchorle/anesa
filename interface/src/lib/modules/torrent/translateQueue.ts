// One polite queue for the keyless translation endpoint: requests run one at a time,
// are spaced out, back off on errors and pause for a while when the service keeps refusing.

export class TranslateError extends Error {
  status: number
  retryAfter: number | undefined

  constructor (status: number, retryAfter?: number) {
    super(`Translation failed: ${status}`)
    this.status = status
    this.retryAfter = retryAfter
  }
}

/** Retry-After is either a number of seconds or an HTTP date. Returns milliseconds. */
export function parseRetryAfter (value: string | null | undefined, now = Date.now()) {
  if (!value) return
  if (/^\d+$/.test(value.trim())) return Number(value) * 1000
  const date = Date.parse(value)
  if (!Number.isNaN(date)) return Math.max(0, date - now)
}

/** Reads errors from both the webview fetch and the native command, which only returns text. */
export function classifyError (error: unknown, now = Date.now()) {
  if (error instanceof TranslateError) {
    return { retryable: error.status === 429 || error.status === 403 || error.status >= 500, retryAfter: error.retryAfter }
  }
  const message = error instanceof Error ? `${error.name} ${error.message}` : String(error)
  const status = Number(/Translation failed: (\d{3})/.exec(message)?.[1] ?? 0)
  const retryAfter = parseRetryAfter(/retry-after=([^;]+)/.exec(message)?.[1], now)
  if (status) return { retryable: status === 429 || status === 403 || status >= 500, retryAfter }
  return { retryable: /TimeoutError|TypeError|timed out|network|error sending request|failed to fetch/i.test(message), retryAfter }
}

export interface QueueOptions {
  now?: () => number
  sleep?: (ms: number) => Promise<void>
  random?: () => number
  spacing?: number
  jitter?: number
  retries?: number
  baseDelay?: number
  maxDelay?: number
  threshold?: number
  cooldown?: number
  onCooldown?: (ms: number) => void
}

export function createQueue ({
  now = Date.now,
  sleep = (ms: number) => new Promise<void>(resolve => setTimeout(resolve, ms)),
  random = Math.random,
  spacing = 1200,
  jitter = 600,
  retries = 6,
  baseDelay = 2000,
  maxDelay = 60_000,
  threshold = 4,
  cooldown = 5 * 60_000,
  onCooldown = (_: number) => {}
}: QueueOptions = {}) {
  let tail: Promise<unknown> = Promise.resolve()
  let notBefore = 0
  let failures = 0
  let notified = false
  const pending = new Map<string, Promise<string>>()

  async function attempt (task: () => Promise<string>) {
    for (let retry = 0; ; retry++) {
      const wait = notBefore - now()
      if (wait > 0) await sleep(wait)
      try {
        const result = await task()
        failures = 0
        notified = false
        notBefore = now() + spacing + random() * jitter
        return result
      } catch (error) {
        const { retryable, retryAfter } = classifyError(error, now())
        notBefore = now() + spacing + random() * jitter
        if (!retryable) throw error

        const backoff = Math.min(maxDelay, baseDelay * 2 ** retry) + random() * baseDelay
        // a server which asks for longer is obeyed, within an hour
        let delay = Math.max(backoff, Math.min(retryAfter ?? 0, 60 * 60_000))
        if (++failures >= threshold) {
          delay = Math.max(delay, cooldown)
          if (!notified) onCooldown(delay)
          notified = true
        }
        // set before giving up, so the next queued request waits too
        notBefore = now() + delay
        if (retry >= retries) throw error
      }
    }
  }

  return function enqueue (key: string, task: () => Promise<string>): Promise<string> {
    const existing = pending.get(key)
    if (existing) return existing
    const result = tail.then(() => attempt(task))
    tail = result.catch(() => {})
    pending.set(key, result)
    const cleanup = () => { pending.delete(key) }
    result.then(cleanup, cleanup)
    return result
  }
}
