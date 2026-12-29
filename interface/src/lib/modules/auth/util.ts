import { derived } from 'svelte/store'

import { episodes, type Media } from '../anilist'

import { authAggregator } from '.'

export function progress (media: { id: number }) {
  return derived(authAggregator.mediaListEntry(media.id), $e => $e?.progress)
}

export function progressVolumes (media: { id: number }) {
  return derived(authAggregator.mediaListEntry(media.id), $e => $e?.progressVolumes)
}

export function fav (media: Pick<Media, 'isFavourite' | 'id'>) {
  return authAggregator.favourite(media)
}

export function list (media: { id: number }) {
  return derived(authAggregator.mediaListEntry(media.id), $e => $e?.status)
}

export function lists (media: { id: number }) {
  return derived(authAggregator.mediaListEntry(media.id), $e => $e?.customLists as Array<{ enabled: boolean, name: string }> | undefined)
}

export function repeat (media: { id: number }) {
  return derived(authAggregator.mediaListEntry(media.id), $e => $e?.repeat)
}

export function score (media: { id: number }) {
  return derived(authAggregator.mediaListEntry(media.id), $e => $e?.score)
}

export function entry (media: { id: number }) {
  return derived(authAggregator.mediaListEntry(media.id), $e => $e)
}

export function of (media: Pick<Media, 'aired' | 'notaired' | 'episodes' | 'id'>, eps?: { episodeCount?: number | null } | null) {
  return derived(progress(media), $prog => {
    const count = episodes(media, eps ?? { episodeCount: $prog })
    if (count === 1 || !count) return

    if (!$prog || $prog === count) return `${count} Episodes`

    return `${$prog} / ${count} Episodes`
  })
}

export function mangaOf (media: Pick<Media, 'chapters' | 'volumes' | 'id'>) {
  return derived(entry(media), $e => {
    const chapterCount = media.chapters
    const volumeCount = media.volumes
    const chaptersRead = $e?.progress ?? 0
    const volumesRead = $e?.progressVolumes ?? 0
    const plural = (count: number, word: string) => `${count} ${word}${count === 1 ? '' : 's'}`

    if (chapterCount) {
      if ($e?.status === 'COMPLETED' || (chaptersRead > 0 && chaptersRead >= chapterCount)) return plural(chapterCount, 'Chapter')
      return chaptersRead > 0 ? `${chaptersRead} / ${plural(chapterCount, 'Chapter')}` : plural(chapterCount, 'Chapter')
    }
    if (chaptersRead > 0) return plural(chaptersRead, 'Chapter')
    if (volumeCount) {
      return volumesRead > 0 && volumesRead < volumeCount ? `${volumesRead} / ${plural(volumeCount, 'Volume')}` : plural(volumeCount, 'Volume')
    }
    return undefined
  })
}
