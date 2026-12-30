// Lucide-style outline icons rendered as React elements for the upstream Liquid Glass
// components (which take icons as ReactNode). The Svelte app keeps using @lucide/svelte.
import { createElement, type ReactNode } from 'react'

type IconShape = {
  paths: string[]
  circles?: Array<[number, number, number]>
  fill?: boolean
}

const shapes: Record<string, IconShape> = {
  activity: {
    paths: [
      'M22 12h-2.48a2 2 0 0 0-1.93 1.46l-2.35 8.36a.25.25 0 0 1-.48 0L9.24 2.18a.25.25 0 0 0-.48 0l-2.35 8.36A2 2 0 0 1 4.49 12H2'
    ]
  },
  'arrow-down': { paths: ['M12 5v14', 'm19 12-7 7-7-7'] },
  'arrow-up': { paths: ['m5 12 7-7 7 7', 'M12 19V5'] },
  'bookmark': { paths: ['m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z'] },
  'check': { paths: ['M20 6 9 17l-5-5'] },
  'chevron-down': { paths: ['m6 9 6 6 6-6'] },
  'chevron-right': { paths: ['m9 18 6-6-6-6'] },
  'clock': { circles: [[12, 12, 10]], paths: ['M12 6v6l4 2'] },
  'copy': {
    paths: ['M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2'],
    circles: []
  },
  'door-open': {
    paths: [
      'M13 4h3a2 2 0 0 1 2 2v14',
      'M2 20h3',
      'M13 20h9',
      'M10 12v.01',
      'M13 4.562v16.157a1 1 0 0 1-1.242.97L5 20.5V5.13a1 1 0 0 1 .757-.97l7-1.5A1 1 0 0 1 13 4.562Z'
    ]
  },
  'download': {
    paths: ['M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4', 'm7 10 5 5 5-5', 'M12 15V3']
  },
  'external-link': {
    paths: ['M15 3h6v6', 'M10 14 21 3', 'M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6']
  },
  'filter': { paths: ['M22 3H2l8 9.46V19l4 2v-8.54L22 3z'] },
  'heart': { paths: ['M19 14c1.49-1.46 3-3.21 3-5.5A5.5 5.5 0 0 0 16.5 3c-1.76 0-3 .5-4.5 2-1.5-1.5-2.74-2-4.5-2A5.5 5.5 0 0 0 2 8.5c0 2.3 1.5 4.05 3 5.5l7 7Z'] },
  'history': {
    paths: ['M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8', 'M3 3v5h5', 'M12 7v5l4 2']
  },
  'image': {
    paths: ['m21 15-3.086-3.086a2 2 0 0 0-2.828 0L6 21', 'M4 3h16a1 1 0 0 1 1 1v16a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1Z'],
    circles: [[9, 9, 2]]
  },
  'maximize': {
    paths: ['M8 3H5a2 2 0 0 0-2 2v3', 'M21 8V5a2 2 0 0 0-2-2h-3', 'M3 16v3a2 2 0 0 0 2 2h3', 'M16 21h3a2 2 0 0 0 2-2v-3']
  },
  'message-square': { paths: ['M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z'] },
  'more-horizontal': { paths: [], circles: [[5, 12, 1], [12, 12, 1], [19, 12, 1]] },
  'pause': { paths: ['M7 4h3v16H7z', 'M14 4h3v16h-3z'], fill: true },
  'play': { paths: ['M7 4.5v15l12-7.5z'], fill: true },
  'plus': { paths: ['M5 12h14', 'M12 5v14'] },
  'rotate-ccw': { paths: ['M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8', 'M3 3v5h5'] },
  'search': { paths: ['m21 21-4.3-4.3'], circles: [[11, 11, 8]] },
  'send-horizontal': { paths: ['m3 3 3 9-3 9 19-9Z', 'M6 12h16'] },
  'settings': {
    paths: [
      'M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.6 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.6a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z'
    ],
    circles: [[12, 12, 3]]
  },
  'shield-alert': {
    paths: ['M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z', 'M12 8v4', 'M12 16h.01']
  },
  'skip-back': { paths: ['M19 20 9 12l10-8z', 'M5 19V5'] },
  'skip-forward': { paths: ['M5 4l10 8-10 8z', 'M19 5v14'] },
  'sliders-horizontal': {
    paths: ['M21 4h-7', 'M10 4H3', 'M21 12h-9', 'M8 12H3', 'M21 20h-5', 'M12 20H3', 'M14 2v4', 'M8 10v4', 'M16 18v4']
  },
  'sparkles': { paths: ['M12 3c.6 4.6 2.4 6.4 7 7-4.6.6-6.4 2.4-7 7-.6-4.6-2.4-6.4-7-7 4.6-.6 6.4-2.4 7-7Z', 'M5 3v4', 'M3 5h4', 'M19 17v4', 'M17 19h4'] },
  'trash': {
    paths: ['M3 6h18', 'M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6', 'M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2', 'M10 11v6', 'M14 11v6']
  },
  'user-plus': {
    paths: ['M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2', 'M19 8v6', 'M22 11h-6'],
    circles: [[9, 7, 4]]
  },
  'users': {
    paths: ['M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2', 'M22 21v-2a4 4 0 0 0-3-3.87', 'M16 3.13a4 4 0 0 1 0 7.75'],
    circles: [[9, 7, 4]]
  },
  'volume-2': { paths: ['M11 5 6 9H2v6h4l5 4V5Z', 'M15.5 8.5a5 5 0 0 1 0 7', 'M18.5 5.5a9 9 0 0 1 0 13'] },
  'x': { paths: ['M18 6 6 18', 'm6 6 12 12'] }
}

export type LiquidIconName = keyof typeof shapes

/** An inline SVG icon as a React node, for the upstream React components. */
export function icon (name: LiquidIconName, filled = false): ReactNode {
  const shape = shapes[name]
  if (!shape) return null
  const useFill = shape.fill ?? filled
  const children: ReactNode[] = [
    ...(shape.circles ?? []).map(([cx, cy, r], i) => createElement('circle', { key: `c${i}`, cx, cy, r })),
    ...shape.paths.map((d, i) => createElement('path', { key: `p${i}`, d }))
  ]
  if (name === 'copy') {
    children.push(createElement('rect', { key: 'rect', x: 8, y: 8, width: 14, height: 14, rx: 2, ry: 2 }))
  }
  return createElement(
    'svg',
    {
      viewBox: '0 0 24 24',
      fill: useFill ? 'currentColor' : 'none',
      stroke: useFill ? 'none' : 'currentColor',
      strokeWidth: useFill ? 0 : 2,
      strokeLinecap: 'round',
      strokeLinejoin: 'round',
      'aria-hidden': true
    },
    ...children
  )
}
