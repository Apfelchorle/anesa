import { writable } from 'simple-store-svelte'
import { get } from 'svelte/store'

import type Subtitles from './subtitles'

import native from '#lib/modules/native'
import { settings } from '#lib/modules/settings'

export default class PictureInPicture {
  element = writable<HTMLVideoElement | null>(null)

  video: HTMLVideoElement | null = null
  subtitles: Subtitles | null = null
  renderCanvas: HTMLCanvasElement | null = null

  ctrl = new AbortController()

  constructor () {
    this._attachListeners(document.documentElement, false)

    window.addEventListener('visibilitychange', () => {
      if (get(settings).playerAutoPiP) this.pip(document.visibilityState !== 'visible' && !this.video?.paused)
    }, this.ctrl)
  }

  _setElements (video: HTMLVideoElement, subtitles?: Subtitles, renderCanvas?: HTMLCanvasElement) {
    this.video = video
    this.subtitles = subtitles ?? null
    this.renderCanvas = renderCanvas ?? null
  }

  _attachListeners <T extends HTMLElement> (element: T, once = true): T {
    element.addEventListener('enterpictureinpicture', () => {
      this.element.set(document.pictureInPictureElement as HTMLVideoElement | null)
    }, { signal: this.ctrl.signal, once })
    element.addEventListener('leavepictureinpicture', () => {
      this.element.set(null)
      native.focus()
    }, { signal: this.ctrl.signal, once })
    return element
  }

  pip (enable = !this.element.value) {
    enable ? this._on() : this._off()
  }

  _off () {
    if (this.element.value) document.exitPictureInPicture()
  }

  async _canvasPip (canvas: HTMLCanvasElement) {
    const video = this._attachListeners(document.createElement('video'))
    video.muted = true
    video.srcObject = canvas.captureStream()
    const cleanup = () => {
      video.pause()
      video.srcObject = null
      video.remove()
    }
    video.addEventListener('leavepictureinpicture', cleanup, { once: true })
    try {
      await video.play()
      return await video.requestPictureInPicture()
    } catch (error) {
      cleanup()
      throw error
    }
  }

  async _on () {
    if (this.element.value) return
    if (!this.video) return
    if (!this.subtitles?.jassub) {
      if (!this.renderCanvas) {
        return await this.video.requestPictureInPicture()
      }
      try {
        return await this._canvasPip(this.renderCanvas)
      } catch (error) {
        console.warn('Failed To Enter Picture In Picture', error)
        return
      }
    }

    const canvas = document.createElement('canvas')
    const context = canvas.getContext('2d')
    if (!context) return

    const video = this._attachListeners(document.createElement('video'))
    video.srcObject = canvas.captureStream()
    video.muted = true
    video.play()

    const ctrl = new AbortController()

    const source = () => this.renderCanvas ?? this.video!
    let loop: number
    canvas.width = this.video.videoWidth
    canvas.height = this.video.videoHeight
    this.subtitles.jassub.resize(false, this.video.videoWidth, this.video.videoHeight)
    const renderFrame = () => {
      context.drawImage(source(), 0, 0, canvas.width, canvas.height)
      if (canvas.width && canvas.height && this.subtitles?.jassub?._canvas) context.drawImage(this.subtitles.jassub._canvas, 0, 0, canvas.width, canvas.height)
      loop = this.video!.requestVideoFrameCallback(renderFrame)
    }
    ctrl.signal.addEventListener('abort', () => {
      this.subtitles?.jassub?.resize()
      this.video!.cancelVideoFrameCallback(loop)
      canvas.remove()
      video.pause()
      video.srcObject = null
      video.remove()
    })

    this.ctrl.signal.addEventListener('abort', () => ctrl.abort(), ctrl)
    video.addEventListener('leavepictureinpicture', () => ctrl.abort(), ctrl)
    video.addEventListener('play', () => context.drawImage(source(), 0, 0, canvas.width, canvas.height), ctrl)

    try {
      setTimeout(renderFrame, 10)
      await video.play()
      if (this.video.paused) video.pause()
      const window = await video.requestPictureInPicture()
      window.addEventListener('resize', () => {
        const { width, height } = window
        if (isNaN(width) || isNaN(height)) return
        if (!isFinite(width) || !isFinite(height)) return
        this.subtitles?.jassub?.resize(false, width, height)
      }, ctrl)
    } catch (err) {
      const e = err as Error
      console.warn('Failed To Burn In Subtitles ' + e.stack)
      ctrl.abort()
    }
  }

  destroy () {
    this._off()
    this.ctrl.abort()
    this.element.set(null)
  }
}
