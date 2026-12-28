import native from './native'

import type { TorrentFile } from 'native'

type AddTorrentWithFolder = (
  id: string | ArrayBufferView,
  mediaID: number,
  episode: number,
  background: boolean,
  folderName?: string | null
) => Promise<TorrentFile[]>

/**
 * Wrapper around the third-party `native` contract for newer arguments that
 * the Rust bridge understands but the published TypeScript types do not.
 */
export async function addTorrentWithFolder (
  torrent: string | ArrayBufferView,
  mediaID: number,
  episode: number,
  background: boolean,
  folderName?: string | null
): Promise<TorrentFile[]> {
  const addTorrent: AddTorrentWithFolder = native.addTorrent
  return await addTorrent(torrent, mediaID, episode, background, folderName ?? null)
}
