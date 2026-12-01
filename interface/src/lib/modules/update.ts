import native from './native'

export const outdatedComponent = (async (): Promise<'ui' | 'client' | undefined> => {
  try {
    const hasUpdate = (await native.checkUpdate()) as unknown as boolean
    if (hasUpdate) return 'client'
  } catch (error) {
    console.error('Failed to check for updates', error)
  }
  return undefined
})()

export const uiUpdate = new Promise(resolve => {
  if ('serviceWorker' in navigator) navigator.serviceWorker.addEventListener('controllerchange', resolve, { once: true })
})
