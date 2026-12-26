export type TorrentSecurityStatus = 'pass' | 'warn' | 'fail' | 'info' | 'unknown'

export interface TorrentSecurityFinding {
  id: string
  title: string
  status: TorrentSecurityStatus
  value: string
  explanation: string
}

export interface TorrentSecurityReport {
  scannedAt: number
  overall: TorrentSecurityStatus
  summary: string
  findings: TorrentSecurityFinding[]
}

declare module 'native' {
  interface Native {
    torrentSecurityReport: () => Promise<TorrentSecurityReport>
    setTorrentSecurityScan: (enabled: boolean) => Promise<unknown>
  }
}
