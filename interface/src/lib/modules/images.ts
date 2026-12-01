import native from './native'

/**
 * Fallback for AniList images the webview could not load directly.
 *
 * AniList's image CDN is protected by Cloudflare's bot management. A plain
 * `<img>` request from WebView2 can be answered with a managed challenge
 * (`403` + `cf-mitigated: challenge`) which the image element cannot complete.
 * The interface keeps rendering the original URL first, exactly like it always
 * has; only when that request fails does it fetch the bytes through the Rust
 * proxy and swap in a blob URL.
 */
const ANILIST_IMAGE_HOSTS = ['s4.anilist.co', 's3.anilist.co']
const IMAGE_CACHE_LIMIT = 256

const resolved = new Map<string, string>()
const pending = new Map<string, Promise<string>>()

function parseImageUrl (src: string): URL | undefined {
  try {
    return new URL(src)
  } catch {
    return undefined
  }
}

function isAniListHost (host: string): boolean {
  return ANILIST_IMAGE_HOSTS.includes(host)
}

export function isAniListImage (src: string): boolean {
  const url = parseImageUrl(src)
  return url?.protocol === 'https:' && isAniListHost(url.hostname)
}

function remember (src: string, image: string): string {
  if (resolved.size >= IMAGE_CACHE_LIMIT) {
    const oldest = resolved.keys().next().value
    if (oldest !== undefined) {
      const previous = resolved.get(oldest)
      resolved.delete(oldest)
      if (previous?.startsWith('blob:')) URL.revokeObjectURL(previous)
    }
  }
  resolved.set(src, image)
  return image
}

/**
 * Resolve a failed remote image to something the webview can display.
 *
 * The desktop app fetches AniList images through the Rust proxy and exposes
 * them as blob URLs. Everything else (and the browser build) is left alone.
 */
export async function resolveImage (src: string | null | undefined): Promise<string> {
  if (!src) return ''
  if (!native.isApp || !isAniListImage(src)) return src

  const cached = resolved.get(src)
  if (cached) return cached

  const inflight = pending.get(src)
  if (inflight) return await inflight

  const request = (async () => {
    try {
      const response = await fetch(src, {
        credentials: 'omit',
        headers: { Accept: 'image/avif,image/webp,image/apng,image/svg+xml,image/*,*/*;q=0.8' }
      })
      if (!response.ok) throw new Error(`Image request failed with ${response.status}`)
      const blob = await response.blob()
      if (!blob.type.startsWith('image/')) throw new Error(`Unexpected image content type: ${blob.type}`)
      return remember(src, URL.createObjectURL(blob))
    } catch (error) {
      console.warn('AniList image fallback failed', src, error)
      return src
    } finally {
      pending.delete(src)
    }
  })()

  pending.set(src, request)
  return await request
}

export function clearImageCache (): void {
  for (const value of resolved.values()) {
    if (value.startsWith('blob:')) URL.revokeObjectURL(value)
  }
  resolved.clear()
  pending.clear()
}

export async function unlockAniListImages (): Promise<void> {
  if (!native.isApp) throw new Error('Not running in the app')
  const tauri = (globalThis as { __TAURI__?: { core?: { invoke?: (cmd: string, args?: unknown) => Promise<unknown> } } }).__TAURI__
  const internals = (globalThis as { __TAURI_INTERNALS__?: { invoke?: (cmd: string, args?: unknown) => Promise<unknown> } }).__TAURI_INTERNALS__
  const invoke = tauri?.core?.invoke ?? internals?.invoke
  if (!invoke) throw new Error('Tauri invoke unavailable')
  await invoke('open_anilist_verification')
  clearImageCache()
  location.reload()
}
