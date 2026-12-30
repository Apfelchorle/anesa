# Anesa

[![License: BUSL-1.1](https://img.shields.io/badge/License-BUSL--1.1-blue.svg)](LICENSE)

Anesa is a desktop anime media client built on **Tauri 2 + Rust** (backend) and a **SvelteKit** frontend. It is a port of the Hayase application to a native desktop shell: torrent streaming, AniList/Kitsu/MyAnimeList/SIMKL tracking, embedded subtitle extraction, Watch Together, and an IRC chat.

- **Other languages**: [العربية (Arabic)](README.ar.md) · [日本語 (Japanese)](README.ja.md)
- **Full docs**: [`documentation/`](documentation/)

---

## Table of contents

1. [Features](#features)
2. [Screenshots](#screenshots)
3. [Quick start](#quick-start)
4. [Architecture](#architecture)
5. [Documentation index](#documentation-index)
6. [Contributing](#contributing)
7. [License](#license)

---

## Features

- **Anime tracking**: AniList, Kitsu, MyAnimeList, SIMKL. Search, lists, seasonal schedule, relations, threads.
- **Torrent client**: add magnets/torrents, file listing, HTTP Range streaming, peer/tracker stats, library persistence, speed limits, download directory management.
- **Media player**: native HTML5 + MediaBunny fallback, ASS/SSA subtitle rendering via JASSUB, fonts, chapters, PiP, screenshots.
- **Release notifications**: AniList sub-only release feed with an in-app notification center, read state, and dedupe.
- **Casting**: Chromecast (native CASTV2) and DLNA casting. Not yet validated on real devices.
- **Watch history**: episodes played on this device with resume, plus your AniList anime activity.
- **Settings search**: finds any setting card across all settings pages; open it with the magnifying glass or Alt+F.
- **Sleep mode**: after an idle hour in the background, slows downloads and marks the tray and taskbar icons.
- **Embedded subtitles**: live EBML extraction from the torrent stream (tracks, zlib-compressed, TimestampScale-correct). Works while downloading.
- **Watch Together (W2G)**: P2P lobby over WebRTC, playback sync, shared chat, invite links.
- **Global chat**: IRC (`#hayase-4e63ad915` on hybridirc.com), AniList-linked avatars.
- **Extensions**: user-installable extensions. The Chrome-style plugin host is deferred.
- **Settings**: appearance, player, client, accounts, changelog.

## Screenshots


>Player: ![player](documentation/screenshots/player.png)
> Home: ![home](documentation/screenshots/home.png)
>Client overview: ![client](documentation/screenshots/client-overview.png)
> ![episodes](documentation/screenshots/UI-Onepiece.png)
>Watch Together: ![w2g](documentation/screenshots/w2g.png)
>Settings: ![settings](documentation/screenshots/settings.png)

## Quick start

### Prerequisites

- **Rust** (stable) + `cargo`
- **Node.js** ≥ 22.17 + **pnpm** 10.28
- **Tauri 2** system dependencies (see [Tauri prerequisites](https://tauri.app/start/prerequisites/))

### Install & run (dev)

```bash
# root CLI + frontend deps
pnpm install
cd interface && pnpm install && cd ..

# terminal 1: frontend dev server
cd interface && pnpm dev

# terminal 2: Tauri shell
pnpm tauri dev
```

### Build

```bash
cd interface && pnpm build && cd ..
pnpm tauri build
```

### Tests

```bash
cd src-tauri && cargo fmt --check && cargo test --lib
cd interface && pnpm run test          # sync, lint, GraphQL, svelte-check
cd interface && pnpm run test:unit     # Vitest
node src-tauri/tests/bridge-shim.mjs
```

The same checks run in `.github/workflows/ci.yml` on every pull request.

## Architecture

```
anesa/
├── src-tauri/          # Rust backend (Tauri 2)
│   ├── init-bridge.js  # injected window.native bridge
│   └── src/
│       ├── commands.rs # Tauri command surface
│       ├── torrent/    # librqbit engine, streaming, EBML subtitles
│       ├── player/     # player state
│       ├── events.rs   # event names
│       └── ...
├── interface/          # SvelteKit frontend
│   └── src/
│       ├── routes/     # pages (app/*, setup/*, ...)
│       └── lib/        # components, modules, utils
└── documentation/      # this folder
```

High-level data flow:

```
Frontend (SvelteKit)  <--Tauri IPC/events-->  Rust backend (librqbit)
       │                                              │
       │  native.tracks / native.subtitles / ...      │
       └── HTTP Range stream (127.0.0.1) ────────────┘
```

- The frontend calls `native.*` (bridged to `invoke('torrent_*')`).
- The backend exposes a loopback HTTP server for media streaming with Range support.
- Embedded subtitles are extracted by tapping the player's read stream + a sequential full-file pass.

## Documentation index

| File | Description |
|------|-------------|
| [`documentation/ARCHITECTURE.md`](documentation/ARCHITECTURE.md) | System architecture, data flow, module map |
| [`documentation/FILES.md`](documentation/FILES.md) | Complete file index with per-file purpose |
| [`documentation/DEV_GUIDE.md`](documentation/DEV_GUIDE.md) | New-developer onboarding + senior-dev reference |

## Contributing

See [`interface/CONTRIBUTING.md`](interface/CONTRIBUTING.md). General flow:

1. Fork & clone.
2. Create a feature branch.
3. Run `cargo fmt --check`, `cargo test --lib`, `pnpm check`, and the bridge-shim test before opening a PR (CI runs the same checks).
4. Use `[skip ci]` in commit messages for doc-only changes.

## License

BUSL-1.1 (see `LICENSE` / `interface/LICENSE`).
