import { writable } from 'simple-store-svelte'

/**
 * Below this available space (in bytes), the app shows a critical disk
 * space prompt and refuses to start new downloads.
 */
export const DISK_DANGEROUS_THRESHOLD = 500_000_000 // 500MB

/** Below this available space, show a non-blocking low disk space warning. */
export const DISK_LOW_THRESHOLD = 1_000_000_000 // 1GB

export type DiskSpaceLevel = 'ok' | 'low' | 'critical'

export const diskWarning = writable<number | null>(null)

export function classifyDiskSpace (space: number | null | undefined): DiskSpaceLevel {
  if (space == null || !Number.isFinite(space)) return 'ok'
  if (space < DISK_DANGEROUS_THRESHOLD) return 'critical'
  if (space < DISK_LOW_THRESHOLD) return 'low'
  return 'ok'
}

export function showDiskWarning (space: number) {
  diskWarning.set(space)
}

export function hideDiskWarning () {
  diskWarning.set(null)
}
