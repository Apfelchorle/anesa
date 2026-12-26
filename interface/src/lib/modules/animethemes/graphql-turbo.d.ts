/* eslint-disable */
/* prettier-ignore */
import type { TadaDocumentNode, $tada } from 'gql.tada';

declare module 'gql.tada' {
 interface setupCache {
    /** @gql.tada/hash sha256:851b069dcb8f356c64f0ffebfb5526c6 */
    "\n  query Themes($id: [Int!]) {\n    filterAnimeByExternalSite(site: ANILIST, id: $id) {\n      id,\n      themes {\n        id,\n        type,\n        song {\n          id,\n          title {\n            romaji\n          },\n          staff {\n            id,\n            role,\n            artist {\n              id,\n              name {\n                main\n              }\n            }\n          }\n        },\n        entries {\n          id,\n          episodes,\n          version,\n          videos {\n            nodes {\n              id,\n              link\n            }\n          }\n        }\n      }\n    }\n  }\n":
      TadaDocumentNode<{ filterAnimeByExternalSite: { id: number; themes: { id: number; type: "OP" | "ED" | "IN"; song: { id: number; title: { romaji: string | null; }; staff: { id: number; role: string; artist: { id: number; name: { main: string; }; }; }[]; } | null; entries: { id: number; episodes: string | null; version: number; videos: { nodes: { id: number; link: string; }[]; }; }[]; }[]; }[]; }, { id?: number[] | null | undefined; }, void>;
  }
}
