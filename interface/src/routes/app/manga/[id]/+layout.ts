import { error } from '@sveltejs/kit'

import type { LayoutLoad } from './$types'

import client, { asyncStore } from '#lib/modules/anilist/client'
import { IDMedia } from '#lib/modules/anilist/queries'

export const load: LayoutLoad = async ({ params }) => {
  const id = Number(params.id)
  const info = client.mangaPage(id)
  const store = asyncStore(IDMedia, { id, type: 'MANGA' }, { requestPolicy: 'cache-first' })

  try {
    return {
      info,
      manga: await store
    }
  } catch (err) {
    return error(500, err as Error)
  }
}
