<script lang='ts'>
  import X from '@lucide/svelte/icons/x'
  import { onDestroy, tick } from 'svelte'
  import MagnifyingGlass from 'svelte-radix/MagnifyingGlass.svelte'
  import { toast } from 'svelte-sonner'

  import { genres, genresSet, tags, years, seasons, formats, status, sort, onlist } from './values'

  import type { Search } from '#lib/modules/anilist/queries'
  import type { VariablesOf } from 'gql.tada'

  import { page } from '#lib/app-state'
  import { Bolt, FileImage, Trash } from '#lib/components/icons/animated'
  import { badgeVariants } from '#lib/components/ui/badge'
  import { Button } from '#lib/components/ui/button'
  import { QueryCard, TraceCards } from '#lib/components/ui/cards'
  import { ComboBox } from '#lib/components/ui/combobox'
  import { Input, type FormInputEvent } from '#lib/components/ui/input'
  import { Toggle } from '#lib/components/ui/toggle'
  import { client } from '#lib/modules/anilist'
  import { click, dragScroll } from '#lib/modules/navigate'
  import { breakpoints, cn, debounce, sleep, traceAnime, type TraceAnime } from '#lib/utils'
  import { replaceState } from '$app/navigation'

  const groups = [
    { group: 'Genres', items: genres },
    { group: 'Tags', items: tags }
  ]

  // util

  interface format {
    value: string
    label: string
  }

  function empty (obj: typeof search) {
    return !Object.values(obj).reduce((acc, val) => acc + (val?.length ?? 0), 0)
  }

  function list (obj: typeof search): string[] {
    return Object.values(obj).flatMap(val => {
      if (Array.isArray(val)) {
        if (typeof val[0] === 'number') return 'IDs'
        return val.map(v => (v as format).label)
      }
      return val
    }).filter(a => a) as string[]
  }

  function remove (label: string) {
    if (label === 'IDs') {
      search.ids = undefined
      return
    }
    Object.entries(search).forEach(([key, value]) => {
      const nk = key as keyof typeof search
      if (Array.isArray(value)) {
        search[nk] = value.filter(v => (v as format).label !== label) as format[] & string & Array<number | null> & boolean
      } else if (value === label) {
        search[nk] = '' as format[] & string & Array<number | null> & boolean
      }
    })
  }

  function filterEmpty (obj: typeof search): Partial<typeof search> {
    return Object.fromEntries(Object.entries(obj).filter(([_, v]) => {
      if (typeof v === 'boolean') return true
      return v?.length
    }))
  }

  function variablesToSearch (variables?: VariablesOf<typeof Search>) {
    if (!variables) return
    return {
      ids: variables.ids,
      name: variables.search ?? '',
      onList: onlist.filter(s => s.value === (variables.onList?.toString() ?? 'null')) as format[],
      genres: [
        ...genres.filter(g => (variables.genre ?? []).includes(g.value)),
        ...tags.filter(t => (variables.tag ?? []).includes(t.value))
      ] as format[],
      years: years.filter(y => y.value === ('' + (variables.seasonYear ?? ''))) as format[],
      seasons: seasons.filter(s => s.value === (variables.season ?? '')) as format[],
      formats: formats.filter(f => (variables.format ?? []).includes(f.value)) as format[],
      status: status.filter(s => (variables.status ?? '').includes(s.value)) as format[],
      sort: sort.filter(s => s.value === (variables.sort?.[0] ?? '')) as format[]
    }
  }

  // state
  let search = variablesToSearch($page.state.search) ?? {
    name: '',
    genres: [] as format[],
    years: [] as format[],
    seasons: [] as format[],
    formats: [] as format[],
    status: [] as format[],
    sort: [{
      value: 'TRENDING_DESC',
      label: 'Trending'
    }] as format[],
    ids: undefined,
    onList: [] as format[]
  }

  let pageNumber = 1
  let inputText = search.name

  let traceRequest = 0

  function clear () {
    traceRequest += 1
    search = {
      name: '',
      genres: [],
      years: [],
      seasons: [],
      formats: [],
      status: [],
      sort: [],
      ids: undefined,
      onList: []
    }
    inputText = ''
    pageNumber = 1
    trace = undefined
  }

  let media: Array<ReturnType<typeof client.search>> = []

  onDestroy(clear)

  // handlers

  function searchChanged (s: typeof search) {
    pageNumber = 1
    media = [searchQuery(filterEmpty(s), 1)]
  }

  function searchQuery (filter: Partial<typeof search>, pageIndex: number) {
    const genre = filter.genres?.filter(s => genresSet.has(s.value)).map(g => g.value)
    const tag = filter.genres?.filter(s => !genresSet.has(s.value)).map(g => g.value)

    const search = {
      page: pageIndex,
      ids: filter.ids,
      search: filter.name,
      onList: filter.onList?.[0]?.value === 'true' ? true : filter.onList?.[0]?.value === 'false' ? false : undefined,
      genre: genre?.length ? genre : undefined,
      tag: tag?.length ? tag : undefined,
      seasonYear: filter.years?.length ? parseInt(filter.years[0]!.value) : undefined,
      season: filter.seasons?.[0]!.value as 'WINTER' | 'SPRING' | 'SUMMER' | 'FALL' | undefined,
      format: filter.formats?.map(f => f.value) as Array<'MUSIC' | 'MANGA' | 'TV' | 'TV_SHORT' | 'MOVIE' | 'SPECIAL' | 'OVA' | 'ONA' | 'NOVEL' | 'ONE_SHOT'>,
      status: filter.status?.map(s => s.value) as Array<'FINISHED' | 'RELEASING' | 'NOT_YET_RELEASED' | 'CANCELLED' | 'HIATUS' | null>,
      sort: [filter.sort?.[0]?.value ?? 'SEARCH_MATCH'] as Array<'TITLE_ROMAJI_DESC' | 'ID' | 'START_DATE_DESC' | 'SCORE_DESC' | 'POPULARITY_DESC' | 'TRENDING_DESC' | 'UPDATED_AT_DESC' | 'ID_DESC' | 'TITLE_ROMAJI' | 'TITLE_ENGLISH' | 'TITLE_ENGLISH_DESC' | null>
    }

    tick().then(() => replaceState(location.href, { ...$page.state, search }))

    return client.search(search)
  }

  const debouncedSearch = debounce(updateName, 500)

  function handleInput (e: FormInputEvent) {
    inputText = (e.target as HTMLInputElement).value

    if (inputText.endsWith(' ')) {
      updateName()
    } else {
      debouncedSearch()
    }
  }

  function updateName () {
    debouncedSearch.cancel()
    search.name = inputText.trim()
  }

  $: searchChanged(search)

  $: lastestQuery = media[media.length - 1]
  $: hasNextPage = $lastestQuery?.data?.Page?.pageInfo?.hasNextPage

  let trace: TraceAnime[] | undefined

  async function traceReq (file: File | string) {
    const request = ++traceRequest
    const promise = traceAnime(file)
    toast.promise(promise, {
      description: 'You can also paste an URL to an image.',
      loading: 'Looking up anime for image...',
      success: 'Found anime for image!',
      error: 'Couldn\'t find anime for specified image! Try to remove black bars, or use a more detailed image.'
    })

    try {
      const res = await promise
      if (request !== traceRequest) return

      clear()

      trace = res
      search.ids = [...new Set(res.map(r => r.anilist))]
    } catch (e) {
      console.error(e)
    }
  }

  let tracedImage: File | string | undefined

  $: if ($page.state.image && $page.state.image !== tracedImage) {
    tracedImage = $page.state.image
    traceReq(tracedImage)
  }

  async function imagePicker (e: Event) {
    const target = e.target as HTMLInputElement
    const { files } = target
    if (files?.[0]) {
      traceReq(files[0])
    }
    target.value = ''
  }

  const imageMimeTypes = new Set(['image/avif', 'image/bmp', 'image/gif', 'image/jpeg', 'image/png', 'image/webp'])
  const imageExtension = /\.(avif|bmp|gif|jpe?g|png|webp)$/i
  const maxTraceImageBytes = 10 * 1024 * 1024

  function validateTraceImage (file: File) {
    if (!imageMimeTypes.has(file.type) && !(file.type === '' && imageExtension.test(file.name))) {
      return 'That file is not a supported image. Drop a PNG, JPEG, WebP, GIF, BMP, or AVIF image.'
    }
    if (file.size > maxTraceImageBytes) {
      return 'That image is larger than 10 MB. Try a smaller screenshot or crop it.'
    }
    return undefined
  }

  let draggingImage = false
  let dragDepth = 0

  function hasDraggedFiles (event: DragEvent) {
    return !!event.dataTransfer && Array.from(event.dataTransfer.types).includes('Files')
  }

  function resetImageDrag () {
    draggingImage = false
    dragDepth = 0
  }

  function onImageDragEnter (event: DragEvent) {
    if (!hasDraggedFiles(event)) return
    event.preventDefault()
    dragDepth += 1
    draggingImage = true
  }

  function onImageDragOver (event: DragEvent) {
    if (!hasDraggedFiles(event)) return
    event.preventDefault()
    event.dataTransfer!.dropEffect = 'copy'
  }

  function onImageDragLeave (event: DragEvent) {
    if (!draggingImage) return
    event.preventDefault()
    dragDepth = Math.max(0, dragDepth - 1)
    if (dragDepth === 0) draggingImage = false
  }

  function onImageDrop (event: DragEvent) {
    if (!hasDraggedFiles(event)) return
    event.preventDefault()
    // Keep the global drop handler from navigating with the same image and
    // starting a second trace request.
    event.stopPropagation()
    resetImageDrag()
    const files = event.dataTransfer?.files
    if (!files?.length) return
    if (files.length > 1) {
      toast.error('Drop one image at a time to search for an anime.')
      return
    }
    const file = files[0]
    if (!file) return
    const error = validateTraceImage(file)
    if (error) {
      toast.error('Could not use that image', { description: error })
      return
    }
    traceReq(file)
  }

  function infiniteScroll (div: HTMLDivElement) {
    const ctrl = new AbortController()
    let ticking = false
    div.addEventListener('scrollend', async () => {
      if (!ticking && hasNextPage) {
        const scrollTop = div.scrollTop
        const scrollable = div.scrollHeight - div.clientHeight
        const remaining = scrollable - scrollTop
        if (remaining < 800) {
          pageNumber += 1
          media = [...media, searchQuery(filterEmpty(search), pageNumber)]
          ticking = true
          await sleep(100)
          ticking = false
        }
      }
    }, ctrl)

    return {
      destroy () {
        ctrl.abort()
      }
    }
  }

  const viewer = client.client.viewer

  let pressed = false
</script>

<svelte:window on:drop={resetImageDrag} on:dragend={resetImageDrag} />

<div class='flex flex-col h-full overflow-y-auto overflow-x-clip md:-ml-14 md:pl-14 min-w-0 grow supports-[anchor-scope:--card]:relative'
  use:dragScroll use:infiniteScroll
  on:dragenter={onImageDragEnter}
  on:dragover={onImageDragOver}
  on:dragleave={onImageDragLeave}
  on:drop={onImageDrop}>
  <div class='sticky top-0 z-20 px-2 sm:px-10 pointer-events-auto shrink-0 overflow-clip bg-background pt-5'>
    <div class='flex flex-wrap'>
      {#if !$breakpoints.md}
        <div class='grid items-center min-w-0 flex-1 p-2'>
          <div class='text-xl font-bold mb-1 ml-1'>
            Title
          </div>
          <div class='flex items-center relative group'>
            <Input
              class='pl-9 placeholder:opacity-50 capitalize'
              placeholder='Any'
              id='animeName' type='text' aria-label='Anime title'
              autocomplete='off'
              on:input={handleInput}
              on:blur={updateName}
              bind:value={inputText} />
            <MagnifyingGlass class='h-4 w-4 shrink-0 opacity-50 absolute left-3 group-focus-within:text-accent-foreground text-muted-foreground z-10 pointer-events-none' />
          </div>
        </div>
        <div class='w-auto p-2 gap-4 flex items-end'>
          <Button variant='outline' size='icon' class='border-0 animated-icon' aria-label='Search by image'>
            <label for='search-image' class='contents'>
              <FileImage class='h-4 w-full cursor-pointer' />
            </label>
            <input type='file' class='hidden' id='search-image' accept='image/*' on:input|preventDefault|stopPropagation={imagePicker} />
          </Button>
          <Button variant='outline' size='icon' on:click={clear} aria-label='Clear filters' class='md:flex hidden border-0 animated-icon'>
            <Trash class={cn('size-4', empty(search) ? 'text-muted-foreground opacity-50' : 'text-blue-400')} />
          </Button>
          <Toggle variant='outline' size='icon' class='border-0 md:hidden animated-icon' aria-label='Toggle filters' bind:pressed>
            <Bolt size={18} />
          </Toggle>
        </div>
      {/if}
      {#if pressed || $breakpoints.md}
        <div class='flex md:flex-wrap overflow-y-auto w-full' use:dragScroll>
          {#if $breakpoints.md}
            <div class='grid items-center min-w-44 flex-1 md:basis-auto md:w-1/4 p-2'>
              <div class='text-xl font-bold mb-1 ml-1'>
                Title
              </div>
              <div class='flex items-center relative group'>
                <Input
                  class='pl-9 placeholder:opacity-50 capitalize'
                  placeholder='Any'
                  id='animeName' type='text' aria-label='Anime title'
                  autocomplete='on'
                  on:input={handleInput}
                  on:blur={updateName}
                  bind:value={inputText} />
                <MagnifyingGlass class='h-4 w-4 shrink-0 opacity-50 absolute left-3 group-focus-within:text-accent-foreground text-muted-foreground z-10 pointer-events-none' />
              </div>
            </div>
          {/if}
          <div class='grid items-center min-w-44 flex-1 md:basis-auto md:w-1/4 p-2'>
            <div class='text-xl font-bold mb-1 ml-1'>
              Genres
            </div>
            <ComboBox {groups} multiple={true} bind:value={search.genres} class='w-full' />
          </div>
          <div class='grid items-center min-w-44 flex-1 md:basis-auto md:w-1/4 p-2'>
            <div class='text-xl font-bold mb-1 ml-1'>
              Year
            </div>
            <ComboBox items={years} bind:value={search.years} class='w-full' />
          </div>
          <div class='grid items-center min-w-44 flex-1 md:basis-auto md:w-1/4 p-2'>
            <div class='text-xl font-bold mb-1 ml-1'>
              Season
            </div>
            <ComboBox items={seasons} bind:value={search.seasons} class='w-full' />
          </div>
          <div class='grid items-center p-2 min-w-44 flex-1'>
            <div class='text-xl font-bold mb-1 ml-1'>
              Formats
            </div>
            <ComboBox items={formats} multiple={true} bind:value={search.formats} class='w-full' />
          </div>
          <div class='grid items-center p-2 min-w-44 flex-1'>
            <div class='text-xl font-bold mb-1 ml-1'>
              Status
            </div>
            <ComboBox items={status} multiple={true} bind:value={search.status} class='w-full' />
          </div>
          <div class='grid items-center p-2 min-w-44 flex-1'>
            <div class='text-xl font-bold mb-1 ml-1'>
              Sort
            </div>
            <ComboBox items={sort} bind:value={search.sort} class='w-full' placeholder='Accuracy' />
          </div>
          {#if $viewer?.viewer?.id}
            <div class='grid items-center p-2 min-w-36 flex-1'>
              <div class='text-xl font-bold mb-1 ml-1 text-nowrap'>
                My List
              </div>
              <ComboBox items={onlist} bind:value={search.onList} class='w-full' placeholder='List' />
            </div>
          {/if}
          {#if $breakpoints.md}
            <div class='w-auto p-2 gap-4 flex items-end'>
              <Button variant='outline' size='icon' class='border-0 animated-icon' aria-label='Search by image'>
                <label for='search-image' class='contents'>
                  <FileImage class='h-4 w-full cursor-pointer' />
                </label>
                <input type='file' class='hidden' id='search-image' accept='image/*' on:input|preventDefault|stopPropagation={imagePicker} />
              </Button>
              <Button variant='outline' size='icon' on:click={clear} aria-label='Clear filters' class='border-0 animated-icon'>
                <Trash class={cn('size-4', empty(search) ? 'text-muted-foreground opacity-50' : 'text-blue-400')} />
              </Button>
            </div>
          {/if}
        </div>
      {/if}
    </div>
    <div class='flex flex-row flex-wrap mt-2 min-h-9 pb-1 px-1'>
      {#each list(search) as item (item)}
        <button class={cn(badgeVariants(), 'mx-1.5 my-1 group capitalize text-nowrap')} use:click={() => remove(item)}>
          {item}
          <span class='hidden group-select:block group-select:starting:w-0 group-select:starting:ml-0 group-select:starting:opacity-0 opacity-0 w-0 ml-0 group-select:w-auto group-select:ml-2 group-select:opacity-100 transition-[width,margin,opacity,display] [transition-behavior:allow-discrete]'>
            <X size={12} />
          </span>
        </button>
      {/each}
    </div>
  </div>
  <!-- <div class='md:px-7 pointer-events-auto flex flex-wrap justify-center'> -->
  <div class={cn('md:px-7 pointer-events-auto grid justify-center', trace ? 'md:grid-cols-[repeat(auto-fill,minmax(288px,max-content))]' : 'grid-cols-[repeat(auto-fill,minmax(184px,max-content))]')}>
    {#each media as query, i (i)}
      {#if trace}
        <TraceCards {query} {trace} />
      {:else}
        <QueryCard {query} />
      {/if}
    {/each}
  </div>

  {#if draggingImage}
    <div class='pointer-events-none fixed inset-0 z-50 flex items-center justify-center bg-background/55 p-6 backdrop-blur-sm' role='status' aria-live='polite'>
      <div class='glass-strong flex w-full max-w-md flex-col items-center gap-3 rounded-3xl border-2 border-dashed border-primary/50 px-8 py-10 text-center shadow-2xl'>
        <div class='flex size-14 items-center justify-center rounded-2xl bg-primary/15 text-primary'>
          <FileImage class='size-7' />
        </div>
        <div class='text-lg font-bold'>Drop image to search</div>
        <div class='text-sm text-muted-foreground'>We'll find the anime from that screenshot.</div>
      </div>
    </div>
  {/if}
</div>
