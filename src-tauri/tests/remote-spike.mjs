#!/usr/bin/env node
/**
 * Cross-language check for the remote-access protocol spike.
 *
 * Speaks the same abslink subset as `interface/src/lib/modules/remote.ts`:
 * HKDF-SHA256 over the host key (ASCII hex) with the session as salt and
 * `hayase.local` as info, AES-256-GCM with a 12-byte IV prefix, SSE events, and
 * encrypted POST bodies.
 *
 * Usage (start the Rust example first):
 *   HAYASE_DATA=/tmp/anesa-remote HAYASE_PORT=49734 cargo run --example remote_spike
 *   NODE_EXTRA_CA_CERTS=/tmp/anesa-remote/ca.pem \
 *     HAYASE_KEY=<hex> HAYASE_URL=https://127.0.0.1:49734 node src-tauri/tests/remote-spike.mjs
 */
import assert from 'node:assert/strict'
import { webcrypto as crypto } from 'node:crypto'

const base = process.env.HAYASE_URL ?? 'https://127.0.0.1:49734'
const hostKey = process.env.HAYASE_KEY
if (!hostKey) throw new Error('HAYASE_KEY is required')

const encoder = new TextEncoder()
const decoder = new TextDecoder()
const session = crypto.randomUUID()

const secret = await crypto.subtle.importKey(
  'raw',
  encoder.encode(hostKey),
  'HKDF',
  false,
  ['deriveKey']
)
const key = await crypto.subtle.deriveKey(
  { name: 'HKDF', hash: 'SHA-256', salt: encoder.encode(session), info: encoder.encode('hayase.local') },
  secret,
  { name: 'AES-GCM', length: 256 },
  false,
  ['encrypt', 'decrypt']
)

async function waitForServer () {
  for (let attempt = 0; attempt < 300; attempt++) {
    try {
      const response = await fetch(`${base}/`)
      if (response.ok) return await response.json()
    } catch {}
    await new Promise(resolve => setTimeout(resolve, 100))
  }
  throw new Error(`Server at ${base} did not start`)
}

const discovery = await waitForServer()
assert.equal(discovery.key, hostKey)

const pending = new Map()
let nextId = 0

function request (message) {
  const id = String(++nextId)
  return new Promise((resolve, reject) => {
    const timer = setTimeout(() => {
      pending.delete(id)
      reject(new Error(`Timed out waiting for ${message.type} ${message.path ?? ''}`))
    }, 5000)

    pending.set(id, response => {
      clearTimeout(timer)
      resolve(response)
    })

    void (async () => {
      const iv = crypto.getRandomValues(new Uint8Array(12))
      const plaintext = encoder.encode(JSON.stringify({ id, ...message }))
      const ciphertext = await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, key, plaintext)
      const body = new Uint8Array(iv.length + ciphertext.byteLength)
      body.set(iv)
      body.set(new Uint8Array(ciphertext), iv.length)

      const response = await fetch(`${base}/message/${session}`, { method: 'POST', body })
      if (response.status !== 204) reject(new Error(`POST failed with ${response.status}`))
    })().catch(reject)
  })
}

let markEventsReady
const eventsReady = new Promise(resolve => { markEventsReady = resolve })

async function readEvents () {
  const response = await fetch(`${base}/events/${session}`)
  assert.equal(response.status, 200)
  markEventsReady()

  const reader = response.body.getReader()
  let buffer = ''
  while (true) {
    const { value, done } = await reader.read()
    if (done) break
    buffer += decoder.decode(value, { stream: true })

    let boundary
    while ((boundary = buffer.indexOf('\n\n')) >= 0) {
      const chunk = buffer.slice(0, boundary)
      buffer = buffer.slice(boundary + 2)

      const data = chunk
        .split('\n')
        .filter(line => line.startsWith('data: '))
        .map(line => line.slice(6))
        .join('\n')
      if (!data) continue

      const payload = Uint8Array.from(Buffer.from(data, 'base64'))
      const plaintext = await crypto.subtle.decrypt(
        { name: 'AES-GCM', iv: payload.subarray(0, 12) },
        key,
        payload.subarray(12)
      )
      const message = JSON.parse(decoder.decode(plaintext))
      pending.get(message.id)?.(message)
      pending.delete(message.id)
    }
  }
}

const events = readEvents()
await eventsReady
void events

const echo = await request({
  type: 'APPLY',
  path: ['echo'],
  argumentList: [{ type: 'RAW', value: { hello: 'world' } }]
})
assert.equal(echo.type, 'RAW')
assert.deepEqual(echo.value, { hello: 'world' })

const library = await request({ type: 'APPLY', path: ['library'], argumentList: [] })
assert.equal(library.type, 'RAW')
assert.ok(Array.isArray(library.value))

const missing = await request({ type: 'APPLY', path: ['nope'], argumentList: [] })
assert.equal(missing.type, 'HANDLER')
assert.equal(missing.name, 'throw')
assert.match(missing.value.value.message, /Unknown method/)

const tampered = await fetch(`${base}/message/${session}`, {
  method: 'POST',
  body: crypto.getRandomValues(new Uint8Array(32))
})
assert.equal(tampered.status, 400)

await request({ type: 'RELEASE' })

console.log('remote protocol spike passed')
process.exit(0)
