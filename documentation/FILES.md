### `.github/workflows/`

| File | Purpose |
|------|---------|
| `changelog.yml` | Regenerate `CHANGELOG.md` on push to `master` |
| `ci.yml` | Pull-request CI: frontend lint/check/build, bridge shim, Rust fmt/test |
| `release.yml` | Tag-triggered Tauri build + publish (`v*` + `workflow_dispatch`) |

### `./`

| File | Purpose |
|------|---------|
| `.gitignore` | Git ignore rules |
| `NEXT_MOVES.md` | Current repository state, move order, and PR sequencing |
| `README.md` | Project README (English) |

### `documentation/`

| File | Purpose |
|------|---------|
| `ARCHITECTURE.md` | System overview + module map |
| `BACKEND_PARITY_PLAN.md` | Tauri/Rust vs Electron phased parity plan |
| `CI_IMPROVEMENTS.md` | CI/CD improvement plan |
| `DEV_GUIDE.md` | Developer onboarding, invariants, release |
| `FEATURE_MAP.md` | Feature → file → status map |
| `FILES.md` | Complete per-file listing |
| `DUB_SUB_NOTIFICATIONS.md` | Dub/sub tracking + release-feed/notification design and status |
| `IMPLEMENTATION_PLAN.md` | Detailed next-move breakdowns and verification commands |
| `REBRAND_PLAN.md` | Name candidates, inventory, and rebrand phases |
| `ROADMAP.md` | Shiru parity + phased roadmap |
| `screenshots/` | Documentation screenshots |

### `assets/`

| File | Purpose |
|------|---------|
| `icon.png` | App icon |

### `interface/.github/`

| File | Purpose |
|------|---------|
| `FUNDING.yml` | Frontend file |

### `interface/.github/ISSUE_TEMPLATE/`

| File | Purpose |
|------|---------|
| `bug_report.yml` | Frontend file |
| `config.yml` | Frontend file |
| `feature_request.yml` | Frontend file |

### `interface/`

| File | Purpose |
|------|---------|
| `.gitignore` | Frontend file |
| `.npmrc` | Frontend file |

### `interface/.vscode/`

| File | Purpose |
|------|---------|
| `extensions.json` | Frontend file |
| `launch.json` | Frontend file |
| `settings.json` | Frontend file |

### `interface/`

| File | Purpose |
|------|---------|
| `CONTRIBUTING.md` | Frontend file |
| `LICENSE` | Frontend file |
| `README.md` | Frontend file |
| `SECURITY.md` | Frontend file |
| `SUPPORT.md` | Frontend file |

### `interface/assets/`

| File | Purpose |
|------|---------|
| `Molot-webfont.woff` | Frontend file |
| `logo.svg` | Frontend file |
| `logo_cropped.svg` | Frontend file |
| `twemoji.woff2` | Frontend file |

### `interface/`

| File | Purpose |
|------|---------|
| `components.json` | Frontend file |
| `eslint.config.js` | Frontend file |
| `generateALIntrospection.ts` | Frontend file |
| `package.json` | Frontend file |
| `pnpm-lock.yaml` | Frontend file |
| `pnpm-workspace.yaml` | Frontend file |
| `postcss.config.js` | Frontend file |

### `interface/src/`

| File | Purpose |
|------|---------|
| `app.css` | Frontend file |
| `app.d.ts` | Frontend file |
| `app.html` | Frontend file |
| `hooks.client.ts` | Frontend file |
| `hooks.ts` | Frontend file |

### `interface/src/lib/`

| File | Purpose |
|------|---------|
| `app-state.ts` | Frontend library |

### `interface/src/lib/components/`

| File | Purpose |
|------|---------|
| `Backplate.svelte` | Svelte component |
| `EntryEditor.svelte` | Svelte component |
| `EpisodesList.svelte` | Svelte component |
| `KeepAlive.svelte` | Svelte component |
| `Online.svelte` | Svelte component |
| `Pagination.svelte` | Svelte component |
| `SearchModal.svelte` | Svelte component |
| `SettingCard.svelte` | Svelte component (optional "Not supported" badge) |
| `SettingsNav.svelte` | Svelte component |
| `UnsupportedNotice.svelte` | Inline notice for unimplemented features |
| `Shadow.svelte` | Svelte component |
| `StatusDot.svelte` | Svelte component |

### `interface/src/lib/components/icons/`

| File | Purpose |
|------|---------|
| `Anilist.svelte` | Svelte component |
| `AnilistError.svelte` | Svelte component |
| `Hub.svelte` | Svelte component |
| `Icon.svelte` | Svelte component |
| `Kitsu.svelte` | Svelte component |
| `Logo.svelte` | Svelte component |
| `MyAnimeList.svelte` | Svelte component |
| `PictureInPicture.svelte` | Svelte component |
| `PictureInPictureExit.svelte` | Svelte component |
| `Play.svelte` | Svelte component |
| `Simkl.svelte` | Svelte component |
| `SquiggleArrow.svelte` | Svelte component |
| `Subtitles.svelte` | Svelte component |
| `Volume2.svelte` | Svelte component |

### `interface/src/lib/components/icons/animated/`

| File | Purpose |
|------|---------|
| `bolt.svelte` | Svelte component |
| `bookmark.svelte` | Svelte component |
| `calendar.svelte` | Svelte component |
| `chevronleft.svelte` | Svelte component |
| `chevronright.svelte` | Svelte component |
| `clapperboard.svelte` | Svelte component |
| `cloud-download.svelte` | Svelte component |
| `code.svelte` | Svelte component |
| `download.svelte` | Svelte component |
| `fileimage.svelte` | Svelte component |
| `foldersync.svelte` | Svelte component |
| `heart.svelte` | Svelte component |
| `home.svelte` | Svelte component |
| `index.ts` | Svelte component |
| `login.svelte` | Svelte component |
| `maximize.svelte` | Svelte component |
| `messages.svelte` | Svelte component |
| `minimize.svelte` | Svelte component |
| `pencilline.svelte` | Svelte component |
| `refresh.svelte` | Svelte component |
| `search.svelte` | Svelte component |
| `trash.svelte` | Svelte component |
| `users.svelte` | Svelte component |

### `interface/src/lib/components/ui/avatar/`

| File | Purpose |
|------|---------|
| `avatar-fallback.svelte` | UI component (shadcn-svelte primitive or feature) |
| `avatar-image.svelte` | UI component (shadcn-svelte primitive or feature) |
| `avatar.svelte` | UI component (shadcn-svelte primitive or feature) |
| `avatars.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/badge/`

| File | Purpose |
|------|---------|
| `badge.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/banner/`

| File | Purpose |
|------|---------|
| `banner-image.svelte` | UI component (shadcn-svelte primitive or feature) |
| `banner.svelte` | UI component (shadcn-svelte primitive or feature) |
| `full-banner.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `skeleton-banner.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/button/`

| File | Purpose |
|------|---------|
| `bookmark.svelte` | UI component (shadcn-svelte primitive or feature) |
| `button.svelte` | UI component (shadcn-svelte primitive or feature) |
| `extra.ts` | UI component (shadcn-svelte primitive or feature) |
| `favorite.svelte` | UI component (shadcn-svelte primitive or feature) |
| `hold-to-confirm.svelte` | UI component (shadcn-svelte primitive or feature) |
| `download.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `play.svelte` | UI component (shadcn-svelte primitive or feature) |
| `progress-button.svelte` | UI component (shadcn-svelte primitive or feature) |
| `transition.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/cards/`

| File | Purpose |
|------|---------|
| `YoutubeIframe.svelte` | UI component (shadcn-svelte primitive or feature) |
| `episode.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `preview.svelte` | UI component (shadcn-svelte primitive or feature) |
| `query.svelte` | UI component (shadcn-svelte primitive or feature) |
| `recommendation.svelte` | UI component (shadcn-svelte primitive or feature) |
| `skeleton.svelte` | UI component (shadcn-svelte primitive or feature) |
| `skeletontrace.svelte` | UI component (shadcn-svelte primitive or feature) |
| `small.svelte` | UI component (shadcn-svelte primitive or feature) |
| `trace.svelte` | UI component (shadcn-svelte primitive or feature) |
| `videoframe.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/chat/`

| File | Purpose |
|------|---------|
| `ChatProfile.svelte` | UI component (shadcn-svelte primitive or feature) |
| `MessageToast.svelte` | UI component (shadcn-svelte primitive or feature) |
| `Messages.svelte` | UI component (shadcn-svelte primitive or feature) |
| `UserList.svelte` | UI component (shadcn-svelte primitive or feature) |
| `W2GChatPanel.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/checkbox/`

| File | Purpose |
|------|---------|
| `checkbox.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/combobox/`

| File | Purpose |
|------|---------|
| `ComboboxShell.svelte` | UI component (shadcn-svelte primitive or feature) |
| `combobox.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `singlecombo.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/command/`

| File | Purpose |
|------|---------|
| `command-dialog.svelte` | UI component (shadcn-svelte primitive or feature) |
| `command-empty.svelte` | UI component (shadcn-svelte primitive or feature) |
| `command-group.svelte` | UI component (shadcn-svelte primitive or feature) |
| `command-input.svelte` | UI component (shadcn-svelte primitive or feature) |
| `command-item.svelte` | UI component (shadcn-svelte primitive or feature) |
| `command-list.svelte` | UI component (shadcn-svelte primitive or feature) |
| `command-separator.svelte` | UI component (shadcn-svelte primitive or feature) |
| `command-shortcut.svelte` | UI component (shadcn-svelte primitive or feature) |
| `command.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/context-menu/`

| File | Purpose |
|------|---------|
| `context-menu-checkbox-item.svelte` | UI component (shadcn-svelte primitive or feature) |
| `context-menu-content.svelte` | UI component (shadcn-svelte primitive or feature) |
| `context-menu-item.svelte` | UI component (shadcn-svelte primitive or feature) |
| `context-menu-label.svelte` | UI component (shadcn-svelte primitive or feature) |
| `context-menu-radio-group.svelte` | UI component (shadcn-svelte primitive or feature) |
| `context-menu-radio-item.svelte` | UI component (shadcn-svelte primitive or feature) |
| `context-menu-separator.svelte` | UI component (shadcn-svelte primitive or feature) |
| `context-menu-shortcut.svelte` | UI component (shadcn-svelte primitive or feature) |
| `context-menu-sub-content.svelte` | UI component (shadcn-svelte primitive or feature) |
| `context-menu-sub-trigger.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/dialog/`

| File | Purpose |
|------|---------|
| `dialog-close.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dialog-content.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dialog-context.ts` | UI component (shadcn-svelte primitive or feature) |
| `dialog-description.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dialog-footer.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dialog-header.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dialog-overlay.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dialog-portal.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dialog-root.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dialog-title.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dialog-trigger.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/drawer/`

| File | Purpose |
|------|---------|
| `drawer-content.svelte` | UI component (shadcn-svelte primitive or feature) |
| `drawer-description.svelte` | UI component (shadcn-svelte primitive or feature) |
| `drawer-footer.svelte` | UI component (shadcn-svelte primitive or feature) |
| `drawer-header.svelte` | UI component (shadcn-svelte primitive or feature) |
| `drawer-nested.svelte` | UI component (shadcn-svelte primitive or feature) |
| `drawer-overlay.svelte` | UI component (shadcn-svelte primitive or feature) |
| `drawer-title.svelte` | UI component (shadcn-svelte primitive or feature) |
| `drawer.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/dropdown-menu/`

| File | Purpose |
|------|---------|
| `dropdown-menu-checkbox-item.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dropdown-menu-content.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dropdown-menu-item.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dropdown-menu-label.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dropdown-menu-radio-group.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dropdown-menu-radio-item.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dropdown-menu-separator.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dropdown-menu-shortcut.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dropdown-menu-sub-content.svelte` | UI component (shadcn-svelte primitive or feature) |
| `dropdown-menu-sub-trigger.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/extensions/`

| File | Purpose |
|------|---------|
| `ExtensionCard.svelte` | UI component (shadcn-svelte primitive or feature) |
| `ExtensionInstallPrompt.svelte` | UI component (shadcn-svelte primitive or feature) |
| `ExtensionSettings.svelte` | UI component (shadcn-svelte primitive or feature) |
| `extensions.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/forums/`

| File | Purpose |
|------|---------|
| `Comment.svelte` | UI component (shadcn-svelte primitive or feature) |
| `Comments.svelte` | UI component (shadcn-svelte primitive or feature) |
| `Threads.svelte` | UI component (shadcn-svelte primitive or feature) |
| `Write.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/img/`

| File | Purpose |
|------|---------|
| `banner.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `load.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/input/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `input.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/irc/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `interface.svelte` | UI component (shadcn-svelte primitive or feature) |
| `irc.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/label/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `label.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/markdown/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `markdown.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/menubar/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `menubar.svelte` | UI component (shadcn-svelte primitive or feature) |
| `wrapper.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/player/bunny/`

| File | Purpose |
|------|---------|
| `audioOutput.ts` | UI component (shadcn-svelte primitive or feature) |
| `bunny.svelte` | UI component (shadcn-svelte primitive or feature) |
| `continuousSource.ts` | UI component (shadcn-svelte primitive or feature) |
| `engine.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/player/bunny/extra-codecs/`

| File | Purpose |
|------|---------|
| `codec.worker.ts` | UI component (shadcn-svelte primitive or feature) |
| `decoder.ts` | UI component (shadcn-svelte primitive or feature) |
| `extra-codecs.js` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `shared.ts` | UI component (shadcn-svelte primitive or feature) |
| `worker-client.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/player/bunny/`

| File | Purpose |
|------|---------|
| `helpers.ts` | UI component (shadcn-svelte primitive or feature) |
| `pcmScheduler.worklet.ts` | UI component (shadcn-svelte primitive or feature) |
| `videoPipeline.ts` | UI component (shadcn-svelte primitive or feature) |
| `wakeLock.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/player/`

| File | Purpose |
|------|---------|
| `animations.svelte` | UI component (shadcn-svelte primitive or feature) |
| `castplayer.svelte` | UI component (shadcn-svelte primitive or feature) |
| `chapters.ts` | UI component (shadcn-svelte primitive or feature) |
| `downloadstats.svelte` | UI component (shadcn-svelte primitive or feature) |
| `episodesmodal.svelte` | UI component (shadcn-svelte primitive or feature) |
| `externalplayer.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `keybinds.svelte` | UI component (shadcn-svelte primitive or feature) |
| `maps.ts` | UI component (shadcn-svelte primitive or feature) |
| `mediahandler.svelte` | UI component (shadcn-svelte primitive or feature) |
| `options.svelte` | UI component (shadcn-svelte primitive or feature) |
| `pip.ts` | UI component (shadcn-svelte primitive or feature) |
| `player.svelte` | UI component (shadcn-svelte primitive or feature) |
| `resolver.ts` | UI component (shadcn-svelte primitive or feature) |
| `seekbar.svelte` | UI component (shadcn-svelte primitive or feature) |
| `statsfornerds.svelte` | UI component (shadcn-svelte primitive or feature) |
| `subtitles.ts` | UI component (shadcn-svelte primitive or feature) |
| `thumbnailer.ts` | UI component (shadcn-svelte primitive or feature) |
| `util.ts` | UI component (shadcn-svelte primitive or feature) |
| `volume.svelte` | UI component (shadcn-svelte primitive or feature) |
| `wrapper.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/plugins/`

| File | Purpose |
|------|---------|
| `plugincard.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/popover/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `popover-content.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/profile/`

| File | Purpose |
|------|---------|
| `Profile.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/relations/`

| File | Purpose |
|------|---------|
| `Relations.svelte` | UI component (shadcn-svelte primitive or feature) |
| `TextNode.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/select/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `select-content.svelte` | UI component (shadcn-svelte primitive or feature) |
| `select-item.svelte` | UI component (shadcn-svelte primitive or feature) |
| `select-label.svelte` | UI component (shadcn-svelte primitive or feature) |
| `select-separator.svelte` | UI component (shadcn-svelte primitive or feature) |
| `select-trigger.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/separator/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `separator.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/sheet/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `sheet-content.svelte` | UI component (shadcn-svelte primitive or feature) |
| `sheet-description.svelte` | UI component (shadcn-svelte primitive or feature) |
| `sheet-footer.svelte` | UI component (shadcn-svelte primitive or feature) |
| `sheet-header.svelte` | UI component (shadcn-svelte primitive or feature) |
| `sheet-overlay.svelte` | UI component (shadcn-svelte primitive or feature) |
| `sheet-portal.svelte` | UI component (shadcn-svelte primitive or feature) |
| `sheet-title.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/sidebar/`

| File | Purpose |
|------|---------|
| `SidebarButton.svelte` | UI component (shadcn-svelte primitive or feature) |
| `NotificationCenter.svelte` | Release-notification dialog, unread badge, read/clear actions |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `sidebar.svelte` | UI component (shadcn-svelte primitive or feature) |
| `sidebarlist.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/slider/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `slider.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/sonner/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `sonner.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/switch/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `switch.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/table/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `table-body.svelte` | UI component (shadcn-svelte primitive or feature) |
| `table-caption.svelte` | UI component (shadcn-svelte primitive or feature) |
| `table-cell.svelte` | UI component (shadcn-svelte primitive or feature) |
| `table-footer.svelte` | UI component (shadcn-svelte primitive or feature) |
| `table-head.svelte` | UI component (shadcn-svelte primitive or feature) |
| `table-header.svelte` | UI component (shadcn-svelte primitive or feature) |
| `table-row.svelte` | UI component (shadcn-svelte primitive or feature) |
| `table.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/tabs/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `tabs-content.svelte` | UI component (shadcn-svelte primitive or feature) |
| `tabs-list.svelte` | UI component (shadcn-svelte primitive or feature) |
| `tabs-trigger.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/textarea/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `textarea.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/themes/`

| File | Purpose |
|------|---------|
| `Themes.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/toggle-group/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `toggle-group-item.svelte` | UI component (shadcn-svelte primitive or feature) |
| `toggle-group.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/toggle/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `toggle.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/tooltip/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `tooltip-content.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/torrentclient/`

| File | Purpose |
|------|---------|
| `columnheader.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/torrentclient/files/cells/`

| File | Purpose |
|------|---------|
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `name.svelte` | UI component (shadcn-svelte primitive or feature) |
| `progress.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/torrentclient/files/`

| File | Purpose |
|------|---------|
| `table.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/torrentclient/`

| File | Purpose |
|------|---------|
| `globe.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/torrentclient/library/cells/`

| File | Purpose |
|------|---------|
| `checkboxcell.svelte` | UI component (shadcn-svelte primitive or feature) |
| `date.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `media.svelte` | UI component (shadcn-svelte primitive or feature) |
| `seriesrow.svelte` | UI component (shadcn-svelte primitive or feature) |
| `status.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/torrentclient/library/`

| File | Purpose |
|------|---------|
| `table.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/torrentclient/`

| File | Purpose |
|------|---------|
| `overview.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/torrentclient/peers/cells/`

| File | Purpose |
|------|---------|
| `country.svelte` | UI component (shadcn-svelte primitive or feature) |
| `flags.svelte` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `ip.svelte` | UI component (shadcn-svelte primitive or feature) |
| `progress.svelte` | UI component (shadcn-svelte primitive or feature) |
| `speed.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/torrentclient/peers/`

| File | Purpose |
|------|---------|
| `table.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/torrentclient/`

| File | Purpose |
|------|---------|
| `status.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/torrentclient/torrents/`

| File | Purpose |
|------|---------|
| `table.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/torrentclient/trackers/`

| File | Purpose |
|------|---------|
| `table.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/components/ui/tree/`

| File | Purpose |
|------|---------|
| `context.ts` | UI component (shadcn-svelte primitive or feature) |
| `index.ts` | UI component (shadcn-svelte primitive or feature) |
| `item.svelte` | UI component (shadcn-svelte primitive or feature) |
| `menu.svelte` | UI component (shadcn-svelte primitive or feature) |
| `root.svelte` | UI component (shadcn-svelte primitive or feature) |
| `sub.svelte` | UI component (shadcn-svelte primitive or feature) |

### `interface/src/lib/`

| File | Purpose |
|------|---------|
| `index.ts` | Frontend library |

### `interface/src/lib/modules/anilist/`

| File | Purpose |
|------|---------|
| `client.ts` | Frontend module |

### `interface/src/lib/modules/anilist/exchanges/`

| File | Purpose |
|------|---------|
| `defaultstorage.ts` | Frontend module |
| `error.ts` | Frontend module |
| `offline.ts` | Frontend module |
| `refocus.ts` | Frontend module |
| `retry.ts` | Frontend module |

### `interface/src/lib/modules/anilist/`

| File | Purpose |
|------|---------|
| `gql.ts` | Frontend module |
| `graphql-env.d.ts` | Frontend module |
| `graphql-turbo.d.ts` | Frontend module |
| `index.ts` | Frontend module |
| `queries.ts` | Frontend module |
| `schema.json` | Frontend module |
| `trailer.ts` | Frontend module |
| `types.d.ts` | Frontend module |
| `urql-client.ts` | Frontend module |
| `util.ts` | Frontend module |

### `interface/src/lib/modules/animethemes/`

| File | Purpose |
|------|---------|
| `index.ts` | Frontend module |
| `types.d.ts` | Frontend module |

### `interface/src/lib/modules/anizip/`

| File | Purpose |
|------|---------|
| `index.ts` | Frontend module |
| `types.d.ts` | Frontend module |

### `interface/src/lib/modules/auth/`

| File | Purpose |
|------|---------|
| `client.ts` | Frontend module |
| `index.ts` | Frontend module |
| `kitsu-types.d.ts` | Frontend module |
| `kitsu.ts` | Frontend module |
| `local.ts` | Frontend module |
| `mal.ts` | Frontend module |
| `simkl.ts` | Frontend module |
| `util.ts` | Frontend module |

### `interface/src/lib/modules/`

| File | Purpose |
|------|---------|
| `chromecast.ts` | PresentationRequest fallback; Tauri bridge uses native CASTV2 |
| `notifications.ts` | Release-notification store, AniList feed, dedupe, read state |
| `notifications.test.ts` | Unit tests for notification generation/dedupe/read state |

### `interface/src/lib/modules/extensions/`

| File | Purpose |
|------|---------|
| `extensions.ts` | Frontend module |
| `index.ts` | Frontend module |
| `storage.ts` | Frontend module |
| `types.d.ts` | Frontend module |
| `worker.ts` | Frontend module |

### `interface/src/lib/modules/`

| File | Purpose |
|------|---------|
| `gamepad.ts` | Frontend module |

### `interface/src/lib/modules/geoip/`

| File | Purpose |
|------|---------|
| `index.ts` | Frontend module |
| `utils.ts` | Frontend module |

### `interface/src/lib/modules/`

| File | Purpose |
|------|---------|
| `idle.ts` | Frontend module |

### `interface/src/lib/modules/irc/`

| File | Purpose |
|------|---------|
| `connections.ts` | Frontend module |
| `crypt.ts` | Frontend module |
| `index.ts` | Frontend module |
| `lobby.ts` | Frontend module |

### `interface/src/lib/modules/`

| File | Purpose |
|------|---------|
| `native.ts` | Frontend module |
| `navigate.ts` | Frontend module |
| `online.ts` | Frontend module |
| `remote.ts` | Frontend module |

### `interface/src/lib/modules/settings/`

| File | Purpose |
|------|---------|
| `defaults.ts` | Frontend module |
| `index.ts` | Frontend module |
| `settings.ts` | Frontend module |
| `supports.ts` | Frontend module |
| `util.ts` | Frontend module |

### `interface/src/lib/modules/`

| File | Purpose |
|------|---------|
| `target.ts` | Frontend module |

### `interface/src/lib/modules/torrent/`

| File | Purpose |
|------|---------|
| `client.ts` | Frontend module |
| `index.ts` | Frontend module |

### `interface/src/lib/modules/`

| File | Purpose |
|------|---------|
| `update.ts` | Frontend module |

### `interface/src/lib/modules/w2g/`

| File | Purpose |
|------|---------|
| `events.ts` | Frontend module |
| `index.ts` | Frontend module |
| `lobby.ts` | Frontend module |

### `interface/src/lib/modules/`

| File | Purpose |
|------|---------|
| `watchProgress.ts` | Frontend module |

### `interface/src/lib/`

| File | Purpose |
|------|---------|
| `utils.ts` | Frontend library |

### `interface/src/patches/`

| File | Purpose |
|------|---------|
| `debug.ts` | Frontend file |
| `empty.cjs` | Frontend file |

### `interface/src/routes/`

| File | Purpose |
|------|---------|
| `+error.svelte` | SvelteKit route/page |
| `+layout.svelte` | SvelteKit route/page |
| `+layout.ts` | SvelteKit route/page |
| `+page.svelte` | SvelteKit route/page |
| `+page.ts` | SvelteKit route/page |

### `interface/src/routes/app/`

| File | Purpose |
|------|---------|
| `+error.svelte` | SvelteKit route/page |
| `+layout.svelte` | SvelteKit route/page |
| `+layout.ts` | SvelteKit route/page |

### `interface/src/routes/app/anime/[id]/`

| File | Purpose |
|------|---------|
| `+layout.svelte` | SvelteKit route/page |
| `+layout.ts` | SvelteKit route/page |
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/anime/[id]/thread/[threadId]/`

| File | Purpose |
|------|---------|
| `+layout.svelte` | SvelteKit route/page |
| `+layout.ts` | SvelteKit route/page |
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/chat/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/client/`

| File | Purpose |
|------|---------|
| `+layout.svelte` | SvelteKit route/page |
| `+page.svelte` | SvelteKit route/page |
| `+page.ts` | SvelteKit route/page |

### `interface/src/routes/app/client/downloads/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/client/files/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/client/library/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/client/overview/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/client/peers/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/client/trackers/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/debug/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/extensions/install/[...url]/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |
| `+page.ts` | SvelteKit route/page |

### `interface/src/routes/app/home/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/license/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |
| `+page.ts` | SvelteKit route/page |

### `interface/src/routes/app/player/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/profile/`

| File | Purpose |
|------|---------|
| `+page.ts` | SvelteKit route/page |

### `interface/src/routes/app/schedule/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/search/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |
| `values.ts` | SvelteKit route/page |

### `interface/src/routes/app/settings/`

| File | Purpose |
|------|---------|
| `+layout.svelte` | SvelteKit route/page |
| `+page.svelte` | SvelteKit route/page |
| `+page.ts` | SvelteKit route/page |

### `interface/src/routes/app/settings/accounts/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/settings/app/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/settings/changelog/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/settings/client/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/settings/extensions/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/settings/interface/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/settings/player/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/settings/plugins/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/app/w2g/`

| File | Purpose |
|------|---------|
| `+page.ts` | SvelteKit route/page |

### `interface/src/routes/app/w2g/[id]/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |
| `+page.ts` | SvelteKit route/page |

### `interface/src/routes/authorize/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/local/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |
| `+page.ts` | SvelteKit route/page |

### `interface/src/routes/setup/`

| File | Purpose |
|------|---------|
| `+layout.svelte` | SvelteKit route/page |
| `+layout.ts` | SvelteKit route/page |
| `+page.svelte` | SvelteKit route/page |
| `Footer.svelte` | SvelteKit route/page |
| `Progress.svelte` | SvelteKit route/page |

### `interface/src/routes/setup/extensions/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/setup/network/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/setup/storage/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |

### `interface/src/routes/update/`

| File | Purpose |
|------|---------|
| `+page.svelte` | SvelteKit route/page |
| `+page.ts` | SvelteKit route/page |
| `InstallWaitButton.svelte` | SvelteKit route/page |

### `interface/src/service-worker/`

| File | Purpose |
|------|---------|
| `index.ts` | Frontend file |
| `tsconfig.json` | Frontend file |

### `interface/src/types/`

| File | Purpose |
|------|---------|
| `events.d.ts` | Frontend file |
| `fs.d.ts` | Frontend file |
| `module.d.ts` | Frontend file |
| `node.d.ts` | Frontend file |
| `path.d.ts` | Frontend file |
| `process.d.ts` | Frontend file |

### `interface/static/`

| File | Purpose |
|------|---------|
| `Excalifont-Regular-subset.woff2` | Frontend file |
| `GandhiSans-Bold.woff2` | Frontend file |
| `Molot-webfont-subset.woff` | Frontend file |
| `NotoSans-Bold.woff2` | Frontend file |
| `NotoSansHK.woff2` | Frontend file |
| `NotoSansJP.woff2` | Frontend file |
| `NotoSansKR.woff2` | Frontend file |
| `Roboto.woff2` | Frontend file |
| `bg_grid.jpg` | Frontend file |
| `confused.webp` | Frontend file |
| `flowers.png` | Frontend file |
| `gandhisans.png` | Frontend file |
| `logo_white.svg` | Frontend file |
| `logo_white_fit.svg` | Frontend file |
| `notosans.png` | Frontend file |
| `roboto.png` | Frontend file |
| `twemoji-subset.woff2` | Frontend file |

### `interface/`

| File | Purpose |
|------|---------|
| `tailwind.config.ts` | Frontend file |
| `tsconfig.json` | Frontend file |
| `tsconfig.node.json` | Frontend file |
| `tsconfig.web.json` | Frontend file |
| `vite.config.ts` | Frontend file |

### `./`

| File | Purpose |
|------|---------|
| `package.json` | Root workspace package |
| `pnpm-lock.yaml` | File |
| `pnpm-workspace.yaml` | pnpm workspace config |

### `src-tauri/`

| File | Purpose |
|------|---------|
| `Cargo.lock` | Committed dependency lockfile |
| `Cargo.toml` | Rust crate manifest |
| `build.rs` | Tauri build script |

### `src-tauri/capabilities/`

| File | Purpose |
|------|---------|
| `default.json` | Tauri capability permissions |

### `src-tauri/icons/`

| File | Purpose |
|------|---------|
| `128x128.png` | Tauri asset/config |
| `128x128@2x.png` | Tauri asset/config |
| `32x32.png` | Tauri asset/config |
| `64x64.png` | Tauri asset/config |
| `README.txt` | Tauri asset/config |
| `Square107x107Logo.png` | Tauri asset/config |
| `Square142x142Logo.png` | Tauri asset/config |
| `Square150x150Logo.png` | Tauri asset/config |
| `Square284x284Logo.png` | Tauri asset/config |
| `Square30x30Logo.png` | Tauri asset/config |
| `Square310x310Logo.png` | Tauri asset/config |
| `Square44x44Logo.png` | Tauri asset/config |
| `Square71x71Logo.png` | Tauri asset/config |
| `Square89x89Logo.png` | Tauri asset/config |
| `StoreLogo.png` | Tauri asset/config |

### `src-tauri/icons/android/mipmap-anydpi-v26/`

| File | Purpose |
|------|---------|
| `ic_launcher.xml` | Tauri asset/config |

### `src-tauri/icons/android/mipmap-hdpi/`

| File | Purpose |
|------|---------|
| `ic_launcher.png` | Tauri asset/config |
| `ic_launcher_foreground.png` | Tauri asset/config |
| `ic_launcher_round.png` | Tauri asset/config |

### `src-tauri/icons/android/mipmap-mdpi/`

| File | Purpose |
|------|---------|
| `ic_launcher.png` | Tauri asset/config |
| `ic_launcher_foreground.png` | Tauri asset/config |
| `ic_launcher_round.png` | Tauri asset/config |

### `src-tauri/icons/android/mipmap-xhdpi/`

| File | Purpose |
|------|---------|
| `ic_launcher.png` | Tauri asset/config |
| `ic_launcher_foreground.png` | Tauri asset/config |
| `ic_launcher_round.png` | Tauri asset/config |

### `src-tauri/icons/android/mipmap-xxhdpi/`

| File | Purpose |
|------|---------|
| `ic_launcher.png` | Tauri asset/config |
| `ic_launcher_foreground.png` | Tauri asset/config |
| `ic_launcher_round.png` | Tauri asset/config |

### `src-tauri/icons/android/mipmap-xxxhdpi/`

| File | Purpose |
|------|---------|
| `ic_launcher.png` | Tauri asset/config |
| `ic_launcher_foreground.png` | Tauri asset/config |
| `ic_launcher_round.png` | Tauri asset/config |

### `src-tauri/icons/android/values/`

| File | Purpose |
|------|---------|
| `ic_launcher_background.xml` | Tauri asset/config |

### `src-tauri/icons/`

| File | Purpose |
|------|---------|
| `icon.icns` | Tauri asset/config |
| `icon.ico` | Tauri asset/config |
| `icon.png` | Tauri asset/config |

### `src-tauri/icons/ios/`

| File | Purpose |
|------|---------|
| `AppIcon-20x20@1x.png` | Tauri asset/config |
| `AppIcon-20x20@2x-1.png` | Tauri asset/config |
| `AppIcon-20x20@2x.png` | Tauri asset/config |
| `AppIcon-20x20@3x.png` | Tauri asset/config |
| `AppIcon-29x29@1x.png` | Tauri asset/config |
| `AppIcon-29x29@2x-1.png` | Tauri asset/config |
| `AppIcon-29x29@2x.png` | Tauri asset/config |
| `AppIcon-29x29@3x.png` | Tauri asset/config |
| `AppIcon-40x40@1x.png` | Tauri asset/config |
| `AppIcon-40x40@2x-1.png` | Tauri asset/config |
| `AppIcon-40x40@2x.png` | Tauri asset/config |
| `AppIcon-40x40@3x.png` | Tauri asset/config |
| `AppIcon-512@2x.png` | Tauri asset/config |
| `AppIcon-60x60@2x.png` | Tauri asset/config |
| `AppIcon-60x60@3x.png` | Tauri asset/config |
| `AppIcon-76x76@1x.png` | Tauri asset/config |
| `AppIcon-76x76@2x.png` | Tauri asset/config |
| `AppIcon-83.5x83.5@2x.png` | Tauri asset/config |

### `src-tauri/`

| File | Purpose |
|------|---------|
| `init-bridge.js` | Injected `window.native` bridge + fetch/CORS shim |

### `src-tauri/src/`

| File | Purpose |
|------|---------|
| `commands.rs` | Tauri command surface |
| `discord.rs` | Discord Rich Presence IPC worker |
| `events.rs` | Event name constants |
| `lib.rs` | Tauri app entry, plugin registration |
| `macros.rs` | `warn_once!` logging macro |
| `main.rs` | Binary entry point |
| `player.rs` | Rust source |
| `protocol.rs` | Rust source |
| `proxy.rs` | W2G/proxy helpers |
| `security.rs` | Rust source |
| `settings.rs` | Rust source |

### `src-tauri/src/cast/`

| File | Purpose |
|------|---------|
| `castv2.rs` | CASTV2 protobuf/TLS transport |
| `chromecast.rs` | mDNS Chromecast discovery + device state |
| `mod.rs` | Cast module exports |
| `session.rs` | Receiver launch, media load, sessions, host validation |

### `src-tauri/src/net/`

| File | Purpose |
|------|---------|
| `doh.rs` | DNS-over-HTTPS resolver with TTL cache |
| `mod.rs` | Shared HTTP clients + dynamic CORS allowlist |
| `nat.rs` | NAT-PMP/UPnP port mapping |
| `probe.rs` | Incoming-connection probe |

### `src-tauri/src/remote/`

| File | Purpose |
|------|---------|
| `advertise.rs` | NAT-PMP/UPnP advertisement lifecycle |
| `api.rs` | Torrent API exposed over the abslink channel |
| `auth.rs` | Pairing key + peer classification |
| `channel.rs` | SSE channel framing + HKDF/AES-GCM |
| `crypto.rs` | Remote protocol crypto primitives |
| `dispatch.rs` | APPLY/GET/RELEASE request dispatch |
| `host.rs` | Remote host lifecycle from `remoteAccess` |
| `mdns.rs` | `hayase.local` mDNS advertisement |
| `mod.rs` | Remote module exports |
| `ratelimit.rs` | Per-peer rate limiting |
| `server.rs` | HTTPS axum server + stream/attachment proxy |
| `tls.rs` | Per-install CA and server certificates |

### `src-tauri/src/torrent/`

| File | Purpose |
|------|---------|
| `ebml.rs` | EBML primitives + TimestampScale probe |
| `library.rs` | Library persistence |
| `media.rs` | MKV metadata parsing (disk + stream) |
| `mod.rs` | TorrentBackend trait + shared types + stub |
| `rqbit.rs` | librqbit engine implementation |
| `scrape.rs` | HTTP (BEP 48) + UDP (BEP 15) tracker scrape |
| `stream_server.rs` | Loopback HTTP streaming (Range) + subtitle tap |
| `subtitles.rs` | Live EBML subtitle extractor + tap registry |
| `source/mod.rs` | External `FileSource` trait, `SourceRegistry`, and `SourceReader` |
| `source/http.rs` | HTTP webseed `FileSource` (Range, retries, 429, rate limiting) |

### `src-tauri/src/`

| File | Purpose |
|------|---------|
| `tray.rs` | Rust source |

### `src-tauri/`

| File | Purpose |
|------|---------|
| `tauri.conf.json` | Tauri app config |

### `src-tauri/tests/`

| File | Purpose |
|------|---------|
| `bridge-shim.mjs` | Contract test for `init-bridge.js` and the `native` interface |

