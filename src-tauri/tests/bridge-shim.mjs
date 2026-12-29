import { readFileSync } from 'node:fs'
import vm from 'node:vm'
import assert from 'node:assert/strict'

// Exercises the fetch shim in `init-bridge.js` without a Tauri runtime. The
// Rust side of the proxy is covered by `cargo test --lib proxy::`.
const code = readFileSync(new URL('../init-bridge.js', import.meta.url), 'utf8')

const calls = []
let nativeFetchCalls = 0
const eventListeners = new Map()

const nativeFetch = async () => {
  nativeFetchCalls++
  return new Response('native', { status: 200, headers: { 'x-native': '1' } })
}

const invoke = async (cmd, args) => {
  calls.push({ cmd, args })
  if (cmd === 'enable_cors') return ['cdn.example.com']
  if (cmd === 'cast_discover') return [{ friendlyName: 'Living Room TV', host: 'cast://192.168.1.20' }]
  if (cmd !== 'proxy_fetch') return null
  const body = Buffer.from(JSON.stringify({ ok: true, url: args.request.url })).toString('base64')
  return {
    status: 200,
    status_text: 'OK',
    headers: { 'content-type': 'application/json' },
    body_base64: body
  }
}

globalThis.window = {
  location: { href: 'http://tauri.localhost/' },
  fetch: nativeFetch,
  __TAURI__: {
    core: { invoke },
    event: {
      listen: async (event, handler) => eventListeners.set(event, handler)
    }
  }
}
globalThis.document = {
  readyState: 'complete',
  addEventListener () {},
  createElement () { return {} }
}

vm.runInThisContext(code, { filename: 'init-bridge.js' })
await new Promise(resolve => setTimeout(resolve, 0))

assert.equal(typeof window.fetch, 'function')
assert.equal(typeof window.native.addTorrent, 'function')

// Every method in the shared `Native` contract must exist on the bridge. This
// catches methods that are added to the interface but never wired up.
const nativeSource = readFileSync(new URL('../../interface/node_modules/native/index.ts', import.meta.url), 'utf8')
const nativeInterface = nativeSource.match(/export interface Native \{([\s\S]*?)\n\}/)?.[1]
assert.ok(nativeInterface, 'Native interface not found')
const nativeMethods = [...nativeInterface.matchAll(/^\s{2}([A-Za-z0-9_]+)\??\s*:/gm)]
  .map(match => match[1])
  .filter(name => name !== 'isApp')
for (const method of nativeMethods) {
  assert.equal(typeof window.native[method], 'function', `init-bridge.js is missing native.${method}`)
}

// GET requests to allowlisted hosts are proxied.
let res = await window.fetch('https://hayase.ani.zip/v1/episodes?anilist_id=21')
assert.equal(res.status, 200)
assert.equal(res.url, 'https://hayase.ani.zip/v1/episodes?anilist_id=21')
assert.deepEqual(await res.json(), { ok: true, url: 'https://hayase.ani.zip/v1/episodes?anilist_id=21' })
assert.equal(calls.length, 1)
assert.equal(calls[0].cmd, 'proxy_fetch')
assert.equal(calls[0].args.request.method, 'GET')
assert.equal(calls[0].args.request.body_base64, null)

// Everything else keeps using native fetch.
res = await window.fetch('https://example.com/thing')
assert.equal(await res.text(), 'native')
assert.equal(nativeFetchCalls, 1)
assert.equal(calls.length, 1)

// POST bodies and headers cross the IPC boundary.
res = await window.fetch('https://graphql.anilist.co', {
  method: 'POST',
  headers: { 'Content-Type': 'application/json', Origin: 'http://tauri.localhost' },
  body: JSON.stringify({ query: '{ Viewer { id } }' })
})
assert.equal(res.status, 200)
assert.equal(calls.length, 2)
const post = calls[1].args.request
assert.equal(post.method, 'POST')
assert.equal(post.headers['content-type'], 'application/json')
assert.equal(post.headers.origin, 'http://tauri.localhost')
assert.equal(Buffer.from(post.body_base64, 'base64').toString(), '{"query":"{ Viewer { id } }"}')

// Request objects preserve method/body.
const request = new Request('https://api.trace.moe/search?cutBorders', {
  method: 'POST',
  headers: { 'content-type': 'image/jpeg' },
  body: new Uint8Array([1, 2, 3, 4])
})
res = await window.fetch(request)
assert.equal(res.status, 200)
const reqCall = calls[2].args.request
assert.equal(reqCall.method, 'POST')
assert.deepEqual([...Buffer.from(reqCall.body_base64, 'base64')], [1, 2, 3, 4])

// Pre-aborted requests reject without invoking the backend.
const controller = new AbortController()
controller.abort()
await assert.rejects(
  window.fetch('https://api.aniskip.com/v2/skip-times/21/1', { signal: controller.signal }),
  (err) => err.name === 'AbortError'
)
assert.equal(calls.length, 3)

// Tauri argument casing is camelCase for multi-word args.
await window.native.addTorrent('abc', 21, 3, false)
const addCall = calls.find(c => c.cmd === 'add_torrent')
assert.deepEqual(addCall.args, {
  id: 'abc',
  mediaId: 21,
  episode: 3,
  background: false,
  folderName: null
})

// Optional anime folder names cross the bridge unchanged.
await window.native.addTorrent('abc', 21, 3, false, 'One Piece')
assert.deepEqual(calls.at(-1).args, {
  id: 'abc',
  mediaId: 21,
  episode: 3,
  background: false,
  folderName: 'One Piece'
})

// AniList's image CDN is proxied as well, so the interface can load covers
// through Rust when Cloudflare challenges a plain webview image request.
res = await window.fetch('https://s4.anilist.co/file/anilistcdn/media/anime/cover/medium/bx179950-g95odyBfYEbU.jpg', {
  headers: { Accept: 'image/avif,image/webp,image/*,*/*;q=0.8' }
})
assert.equal(res.status, 200)
const imageCall = calls.at(-1)
assert.equal(imageCall.cmd, 'proxy_fetch')
assert.equal(imageCall.args.request.url, 'https://s4.anilist.co/file/anilistcdn/media/anime/cover/medium/bx179950-g95odyBfYEbU.jpg')
assert.equal(imageCall.args.request.headers.accept, 'image/avif,image/webp,image/*,*/*;q=0.8')

// enableCORS extends the bridge's runtime proxy map for extension hosts.
const added = await window.native.enableCORS(['https://cdn.example.com/file.mkv'])
assert.equal(added, undefined)
const enableCall = calls.find(call => call.cmd === 'enable_cors')
assert.deepEqual(enableCall.args, { urls: ['https://cdn.example.com/file.mkv'] })
res = await window.fetch('https://cdn.example.com/file.mkv')
assert.equal(res.status, 200)
assert.equal(calls.at(-1).cmd, 'proxy_fetch')
assert.equal(calls.at(-1).args.request.url, 'https://cdn.example.com/file.mkv')

// HTTP webseed and Discord RPC bridge methods forward expected camelCase args.
await window.native.createHTTPWebSeed('0123456789abcdef0123456789abcdef01234567', 'https://cdn.example.com/ep1.mkv', 'Bearer tok', 0, 120)
const webseedCall = calls.find(c => c.cmd === 'torrent_create_http_webseed')
assert.deepEqual(webseedCall.args, {
  hash: '0123456789abcdef0123456789abcdef01234567',
  url: 'https://cdn.example.com/ep1.mkv',
  authorization: 'Bearer tok',
  fileIndex: 0,
  rateLimit: 120
})

await window.native.toggleDiscordDetails(false)
assert.deepEqual(calls.find(c => c.cmd === 'toggle_discord_details').args, { enabled: false })

await window.native.setMediaSession({ title: 'Frieren', description: 'Ep 1', image: 'https://example.com/a.jpg' }, 154587, 1440)
assert.deepEqual(calls.find(c => c.cmd === 'set_media_session').args, {
  metadata: { title: 'Frieren', description: 'Ep 1', image: 'https://example.com/a.jpg' },
  mediaId: 154587,
  duration: 1440
})

await window.native.setPositionState({ duration: 1440, position: 42, playbackRate: 1 }, 'playing')
assert.deepEqual(calls.find(c => c.cmd === 'set_position_state').args, {
  state: { duration: 1440, position: 42, playbackRate: 1 },
  paused: 'playing'
})

await window.native.setPlayBackState('paused')
assert.deepEqual(calls.find(c => c.cmd === 'set_play_back_state').args, { state: 'paused' })

// Cast discovery delivers the current device snapshot to late subscribers.
const discovered = []
await window.native.getDisplays(devices => discovered.push(devices))
assert.deepEqual(discovered, [[{ friendlyName: 'Living Room TV', host: 'cast://192.168.1.20' }]])

// Cast playback forwards the full media object plus hash/file id.
const castMedia = {
  contentId: 'http://192.168.1.20:9000/stream/token/hash/0/episode.mkv',
  contentType: 'video/x-matroska',
  streamType: 'BUFFERED',
  metadata: { title: 'Episode 1', episodeNumber: 1 },
  customData: { hash: 'a'.repeat(40), id: 0 }
}
await window.native.castPlay('cast://192.168.1.20', 'a'.repeat(40), 0, castMedia)
const castCall = calls.find(call => call.cmd === 'cast_play')
assert.deepEqual(castCall.args, {
  host: 'cast://192.168.1.20',
  hash: 'a'.repeat(40),
  id: 0,
  media: castMedia
})
await assert.rejects(window.native.castPlay('cast://192.168.1.20', 'a'.repeat(40), 0, {}), /media URL/)
await window.native.castClose('dlna://192.168.1.40')
assert.deepEqual(calls.at(-1), { cmd: 'cast_close', args: { host: 'dlna://192.168.1.40' } })

// Authorize deep links resolve pending AniList code/PKCE and legacy implicit
// flow requests according to their OAuth state parameter.
function emitNavigate (payload) {
  const handler = eventListeners.get('native://navigate')
  assert.equal(typeof handler, 'function')
  handler({ payload })
}
const navigations = []
await window.native.navigate(payload => navigations.push(payload))

const codeAuth = window.native.authAL('https://anilist.co/api/v2/oauth/authorize?response_type=code&state=al-state')
emitNavigate({ target: 'authorize', value: '?code=al-code&state=al-state' })
assert.deepEqual(await codeAuth, { code: 'al-code', state: 'al-state' })
assert.equal(navigations.at(-1).value, '?code=al-code&state=al-state')

const implicitAuth = window.native.authAL('https://anilist.co/api/v2/oauth/authorize?response_type=token&state=token-state')
emitNavigate({ target: 'authorize', value: '#access_token=tok&expires_in=3600&token_type=Bearer' })
assert.deepEqual(await implicitAuth, {
  access_token: 'tok',
  expires_in: '3600',
  token_type: 'Bearer',
  state: ''
})

const deniedAuth = window.native.authAL('https://anilist.co/api/v2/oauth/authorize?response_type=code&state=deny-state')
emitNavigate({ target: 'authorize', value: '?error=access_denied&error_description=Denied&state=deny-state' })
await assert.rejects(deniedAuth, /Denied/)

const malAuth = window.native.authMAL('https://myanimelist.net/v1/oauth2/authorize?state=mal-state')
emitNavigate({ target: 'authorize', value: '?code=mal-code&state=mal-state' })
assert.deepEqual(await malAuth, { code: 'mal-code', state: 'mal-state' })
assert.equal(navigations.at(-1).value, '?code=mal-code&state=mal-state')

console.log('bridge shim tests passed')
