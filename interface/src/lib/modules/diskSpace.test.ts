import { get } from 'svelte/store'
import { beforeEach, describe, expect, it } from 'vitest'

import {
  classifyDiskSpace,
  DISK_DANGEROUS_THRESHOLD,
  DISK_LOW_THRESHOLD,
  diskWarning,
  hideDiskWarning,
  showDiskWarning
} from './diskSpace'

describe('classifyDiskSpace', () => {
  it('classifies available space into ok, low and critical bands', () => {
    expect(classifyDiskSpace(null)).toBe('ok')
    expect(classifyDiskSpace(undefined)).toBe('ok')
    expect(classifyDiskSpace(Number.NaN)).toBe('ok')
    expect(classifyDiskSpace(DISK_LOW_THRESHOLD)).toBe('ok')
    expect(classifyDiskSpace(DISK_LOW_THRESHOLD - 1)).toBe('low')
    expect(classifyDiskSpace(DISK_DANGEROUS_THRESHOLD)).toBe('low')
    expect(classifyDiskSpace(DISK_DANGEROUS_THRESHOLD - 1)).toBe('critical')
    expect(classifyDiskSpace(0)).toBe('critical')
  })
})

describe('diskWarning store', () => {
  beforeEach(() => hideDiskWarning())

  it('shares the critical warning state and clears it', () => {
    expect(get(diskWarning)).toBeNull()
    showDiskWarning(123)
    expect(get(diskWarning)).toBe(123)
    hideDiskWarning()
    expect(get(diskWarning)).toBeNull()
  })
})
