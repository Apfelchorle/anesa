export { genres, genresSet, tags, years, onlist } from '../search/values'

export const formats = [
  {
    value: 'MANGA',
    label: 'Manga'
  },
  {
    value: 'NOVEL',
    label: 'Novel'
  },
  {
    value: 'ONE_SHOT',
    label: 'One Shot'
  }
] as const

export const status = [
  {
    value: 'RELEASING',
    label: 'Releasing'
  },
  {
    value: 'FINISHED',
    label: 'Finished'
  },
  {
    value: 'NOT_YET_RELEASED',
    label: 'Not Yet Released'
  },
  {
    value: 'HIATUS',
    label: 'Hiatus'
  },
  {
    value: 'CANCELLED',
    label: 'Cancelled'
  }
] as const

export const sort = [
  {
    value: 'TRENDING_DESC',
    label: 'Trending'
  },
  {
    value: 'POPULARITY_DESC',
    label: 'Popularity'
  },
  {
    value: 'SCORE_DESC',
    label: 'Score'
  },
  {
    value: 'FAVOURITES_DESC',
    label: 'Favourites'
  },
  {
    value: 'UPDATED_AT_DESC',
    label: 'Updated Date'
  },
  {
    value: 'START_DATE_DESC',
    label: 'Start Date'
  },
  {
    value: 'TITLE_ROMAJI',
    label: 'Name'
  },
  {
    value: 'CHAPTERS_DESC',
    label: 'Chapters'
  },
  {
    value: 'VOLUMES_DESC',
    label: 'Volumes'
  }
] as const
