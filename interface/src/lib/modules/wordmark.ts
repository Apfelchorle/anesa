const cache = new Map<string, string>()

function wrapLines (text: string, maxWidth: number): string[] {
  const words = text.trim().split(/\s+/)
  const lines: string[] = []
  let current = ''
  for (const word of words) {
    const next = current ? `${current} ${word}` : word
    if (current && maxWidth > 0 && next.length > Math.max(10, Math.floor(maxWidth / 42))) {
      lines.push(current)
      current = word
    } else {
      current = next
    }
  }
  if (current) lines.push(current)
  return lines.slice(0, 3)
}

/**
 * Render an anime title as a transparent PNG wordmark. Mirrors the Stremio
 * loading card's title art, without shipping any external image assets.
 */
export function animeWordmarkPng (text: string, accent = '#ffffff'): string | undefined {
  if (typeof document === 'undefined') return undefined
  const title = (text || 'Anime').trim()
  const key = `${title}|${accent}`
  const cached = cache.get(key)
  if (cached) return cached

  try {
    const width = 1024
    const height = 320
    const canvas = document.createElement('canvas')
    canvas.width = width
    canvas.height = height
    const ctx = canvas.getContext('2d')
    if (!ctx) return undefined

    const lines = wrapLines(title, width)
    const fontSize = lines.length > 2 ? 68 : lines.length > 1 ? 78 : 88
    ctx.font = `900 ${fontSize}px Nunito, "Noto Sans JP", system-ui, sans-serif`
    ctx.textAlign = 'center'
    ctx.textBaseline = 'middle'

    const lineHeight = fontSize * 1.12
    const startY = height / 2 - ((lines.length - 1) * lineHeight) / 2
    const gradient = ctx.createLinearGradient(0, 0, width, height)
    gradient.addColorStop(0, accent)
    gradient.addColorStop(0.55, '#ffffff')
    gradient.addColorStop(1, accent)

    for (let pass = 0; pass < 2; pass++) {
      lines.forEach((line, index) => {
        const y = startY + index * lineHeight
        if (pass === 0) {
          ctx.shadowColor = 'rgba(0, 0, 0, 0.75)'
          ctx.shadowBlur = 28
          ctx.shadowOffsetY = 10
          ctx.lineWidth = 18
          ctx.lineJoin = 'round'
          ctx.strokeStyle = 'rgba(0, 0, 0, 0.72)'
          ctx.strokeText(line, width / 2, y, width - 96)
        } else {
          ctx.shadowColor = 'transparent'
          ctx.fillStyle = gradient
          ctx.fillText(line, width / 2, y, width - 96)
        }
      })
    }

    const url = canvas.toDataURL('image/png')
    cache.set(key, url)
    return url
  } catch {
    return undefined
  }
}
