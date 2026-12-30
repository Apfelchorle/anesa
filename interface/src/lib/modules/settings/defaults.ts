import SUPPORTS from './supports'

import type { languageCodes, playerUpscales, subtitleResolutions, videoResolutions } from './util'

const mobileUA = typeof navigator !== 'undefined' && /Android|iPhone|iPad|iPod|Mobile/i.test(navigator.userAgent)
const smallScreen = typeof window !== 'undefined' && !!window.matchMedia?.('(max-width: 767px)').matches

export type DesignMode = 'modern' | 'classic'

export interface TabDesigns {
  player: DesignMode
  search: DesignMode
  w2g: DesignMode
  downloads: DesignMode
  history: DesignMode
}

export type TabDesignKey = keyof TabDesigns

const defaultTabDesigns: TabDesigns = {
  player: 'modern',
  search: 'modern',
  w2g: 'modern',
  downloads: 'modern',
  history: 'modern'
}

export default {
  volume: 1,
  playerAutoplay: true,
  playerAutoPiP: false,
  playerPause: true,
  playerAutocomplete: true,
  playerDeband: false,
  playerLoadingSpinnerPosition: 'below' as 'below' | 'above' | 'left' | 'right',
  playerMenuStripes: true,
  menuStyle: 'modern' as DesignMode,
  tabDesigns: defaultTabDesigns,
  playerUpscale: 'off' as keyof typeof playerUpscales,
  playerCustom: SUPPORTS.isMobile && !(SUPPORTS.isAndroidTV && SUPPORTS.isUnderPowered),
  subtitleStyle: 'none' as 'none' | 'gandhisans' | 'notosans' | 'roboto',
  searchQuality: '1080' as keyof typeof videoResolutions,
  searchFiltersOpen: !SUPPORTS.isMobile && !mobileUA && !smallScreen,
  searchAutoSelect: true,
  lookupPreference: 'quality' as 'quality' | 'size' | 'seeders',
  torrentSpeed: 40,
  torrentPersist: false,
  torrentDHT: false,
  torrentPeX: false,
  torrentPort: 0,
  torrentStreamedDownload: true,
  backgroundDownloads: false,
  dhtPort: 0,
  maxConns: 80,
  connectionBudget: 500,
  subtitleRenderHeight: SUPPORTS.isMobile ? '720' : '0' as keyof typeof subtitleResolutions,
  subtitleLanguage: 'eng' as keyof typeof languageCodes,
  subtitleExtraLanguages: [] as string[],
  subtitleFollowVoice: false,
  subtitleVoiceStartColor: '#f9a8d4',
  subtitleVoiceEndColor: '#a78bfa',
  audioLanguage: 'jpn' as keyof typeof languageCodes,
  enableDoH: false,
  hideToTray: false,
  sleepMode: true,
  torrentSecurityScan: true,
  doHURL: 'https://cloudflare-dns.com/dns-query',
  showDetailsInRPC: true,
  showNavigation: false,
  legacyUI: false,
  torrentPath: '',
  angle: 'default' as 'default' | 'd3d11' | 'd3d9' | 'warp' | 'gl' | 'gles' | 'swiftshader' | 'vulkan' | 'metal',
  uiScale: 1,
  titleType: 'ANILIST' as 'ANILIST' | 'ROMAJI' | 'ENGLISH' | 'NATIVE',
  enableExternal: false,
  playerPath: '',
  playerSeek: '2',
  playerSkip: false,
  playerSkipFiller: false,
  minimalPlayerUI: false,
  androidStorageType: 'cache',
  showHentai: false,
  hideSpoilers: false,
  releaseNotifications: true,
  showWatchTime: true,
  sidebarLogo: 'pfp' as 'app' | 'pfp',
  showHomeTab: true,
  showSearchTab: true,
  showMangaTab: true,
  showScheduleTab: true,
  showTogetherTab: true,
  showChatTab: true,
  showClientTab: true,
  showNotificationsTab: true,
  showHistoryTab: true,
  showProfileTab: true,
  showRelationsTab: true,
  showThreadsTab: true,
  showThemesTab: true,
  showRecommendationsTab: true,
  theme: 'default' as 'default' | 'light' | 'catppuccin' | 'dracula' | 'gruvbox' | 'lavender' | 'system' | 'custom',
  customThemeColors: {
    '--custom-background': '#000000',
    '--custom-foreground': '#fafafa',
    '--custom-muted': '#0a0a0a',
    '--custom-muted-foreground': '#7f7f7f',
    '--custom-card': '#0a0a0a',
    '--custom-card-foreground': '#fafafa',
    '--custom-popover': '#0a0a0a',
    '--custom-popover-foreground': '#fafafa',
    '--custom-border': '#262626',
    '--custom-input': '#333333',
    '--custom-primary': '#fafafa',
    '--custom-primary-foreground': '#1a1a1a',
    '--custom-secondary': '#2a2a2a',
    '--custom-secondary-foreground': '#fafafa',
    '--custom-accent': '#141414',
    '--custom-accent-foreground': '#fafafa',
    '--custom-destructive': '#7f1d1d',
    '--custom-destructive-foreground': '#fafafa',
    '--custom-ring': '#d4d4d4'
  },
  nzbDomain: '',
  nzbLogin: '',
  nzbPassword: '',
  nzbPort: 119,
  nzbPoolSize: 4,
  remoteAccess: 'off' as 'off' | 'local' | 'localAndRemote'
}
