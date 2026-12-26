export type PlayerUpscale = 'off' | 'fast' | 'balanced' | 'quality'

export type UpscaleStatus = 'off' | 'loading' | 'active' | 'failed'

export interface UpscaleState {
  status: UpscaleStatus
  canvas?: HTMLCanvasElement
}

export interface UpscaleActionOptions {
  mode: PlayerUpscale
  onState: (state: UpscaleState) => void
}

interface VideoUpscalerLike {
  attachVideo: (video: HTMLVideoElement, canvas: HTMLCanvasElement) => void
  detachVideo: () => void
  start: () => void
  stop: () => void
}

function waitForMetadata (video: HTMLVideoElement, signal: AbortSignal): Promise<boolean> {
  if (signal.aborted) return Promise.resolve(false)
  if (video.readyState >= 1) return Promise.resolve(video.videoWidth > 0 && video.videoHeight > 0)
  return new Promise(resolve => {
    const finish = (value: boolean) => {
      video.removeEventListener('loadedmetadata', onMetadata)
      video.removeEventListener('error', onError)
      signal.removeEventListener('abort', onAbort)
      resolve(value)
    }
    const onMetadata = () => finish(video.videoWidth > 0 && video.videoHeight > 0)
    const onError = () => finish(false)
    const onAbort = () => finish(false)
    video.addEventListener('loadedmetadata', onMetadata, { once: true })
    video.addEventListener('error', onError, { once: true })
    signal.addEventListener('abort', onAbort, { once: true })
  })
}

function supportsDimensions (width: number, height: number) {
  if (!Number.isFinite(width) || !Number.isFinite(height) || width < 1 || height < 1) return false
  const probe = document.createElement('canvas')
  const gl = probe.getContext('webgl')
  if (!gl) return false
  const maxTextureSize = Number(gl.getParameter(gl.MAX_TEXTURE_SIZE))
  gl.getExtension('WEBGL_lose_context')?.loseContext()
  // The 2x output texture is allocated at twice the source dimensions.
  return width * 2 <= maxTextureSize && height * 2 <= maxTextureSize
}

/**
 * Lazy-loads Anime4K.js and renders the 2x CNN upscale onto a sibling canvas.
 * The source video stays visible if WebGL/shader setup fails or is unsupported.
 */
export function createUpscale (video: HTMLVideoElement, options: UpscaleActionOptions) {
  let currentOptions = options
  let runId = 0
  let disposed = false
  let canvas: HTMLCanvasElement | null = null
  let upscaler: VideoUpscalerLike | null = null
  let pending: AbortController | null = null

  const report = (state: UpscaleState) => {
    if (disposed) return
    currentOptions.onState(state)
  }

  const teardown = (removeCanvas = true) => {
    runId++
    pending?.abort()
    pending = null
    try {
      upscaler?.detachVideo()
    } catch (error) {
      console.warn('Failed to detach Anime4K renderer:', error)
    }
    upscaler = null
    if (canvas) {
      canvas.removeEventListener('webglcontextlost', handleContextLost)
      if (removeCanvas) canvas.remove()
      canvas = null
    }
  }

  function handleContextLost (event: Event) {
    event.preventDefault()
    if (disposed) return
    teardown()
    report({ status: 'failed' })
  }

  const fail = (error: unknown, generation?: number) => {
    if (disposed || (generation !== undefined && generation !== runId)) return
    console.warn('Failed to start Anime4K upscaling:', error)
    teardown()
    report({ status: 'failed' })
  }

  async function start (mode: PlayerUpscale) {
    teardown()
    if (mode === 'off') {
      report({ status: 'off' })
      return
    }

    const generation = runId
    const controller = new AbortController()
    pending = controller
    try {
      report({ status: 'loading' })
      const ready = await waitForMetadata(video, controller.signal)
      if (disposed || generation !== runId || controller.signal.aborted) return
      if (!ready) throw new Error('Video dimensions are unavailable for upscaling')
      if (!supportsDimensions(video.videoWidth, video.videoHeight)) {
        throw new Error('Video dimensions are not supported by WebGL upscaling')
      }

      const module = await import('./anime4k-runtime')
      if (disposed || generation !== runId || controller.signal.aborted) return

      const { VideoUpscaler } = module
      if (!VideoUpscaler.isSupported()) throw new Error('Float linear WebGL textures are unavailable')

      const config = mode === 'fast'
        ? module.ANIME4KJS_SIMPLE_S_2X
        : mode === 'balanced'
          ? module.ANIME4KJS_SIMPLE_M_2X
          : module.ANIME4KJS_SIMPLE_L_2X

      const nextCanvas = document.createElement('canvas')
      nextCanvas.className = 'anime4k-canvas w-full h-full pointer-events-none object-contain'
      canvas = nextCanvas
      video.before(nextCanvas)
      nextCanvas.addEventListener('webglcontextlost', handleContextLost)

      const renderer = new VideoUpscaler(config)
      upscaler = renderer
      renderer.attachVideo(video, nextCanvas)
      renderer.start()
      if (nextCanvas.style.visibility !== 'visible') throw new Error('WebGL upscaling did not initialize')

      pending = null
      report({ status: 'active', canvas: nextCanvas })
    } catch (error) {
      fail(error, generation)
    }
  }

  start(options.mode).catch(error => console.warn('Anime4K upscale transition failed:', error))

  return {
    update (nextOptions: UpscaleActionOptions) {
      const modeChanged = nextOptions.mode !== currentOptions.mode
      currentOptions = nextOptions
      if (modeChanged) start(nextOptions.mode).catch(error => console.warn('Anime4K upscale transition failed:', error))
    },
    destroy () {
      teardown()
      disposed = true
      currentOptions.onState({ status: 'off' })
    }
  }
}
