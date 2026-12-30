<script lang='ts'>
  import ChevronDown from '@lucide/svelte/icons/chevron-down'
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal'
  import X from '@lucide/svelte/icons/x'
  import { onDestroy, tick } from 'svelte'
  import MagnifyingGlass from 'svelte-radix/MagnifyingGlass.svelte'
  import { toast } from 'svelte-sonner'

  import { genres, genresSet, tags, years, seasons, formats, status, sort, onlist } from './values'

  import type { Search } from '#lib/modules/anilist/queries'
  import type { VariablesOf } from 'gql.tada'

  import { page } from '#lib/app-state'
  import { FileImage, Trash } from '#lib/components/icons/animated'
  import { badgeVariants } from '#lib/components/ui/badge'
  import { Button } from '#lib/components/ui/button'
  import { QueryCard, TraceCards } from '#lib/components/ui/cards'
  import { ComboBox } from '#lib/components/ui/combobox'
  import { Input, type FormInputEvent } from '#lib/components/ui/input'
  import Glass from '#lib/components/ui/liquid-glass/Glass.svelte'
  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'
  import { client } from '#lib/modules/anilist'
  import { click, dragScroll } from '#lib/modules/navigate'
  import { settings } from '#lib/modules/settings'
  import { cn, debounce, sleep, traceAnime, type TraceAnime } from '#lib/utils'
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
    if (search.name === label) {
      debouncedSearch.cancel()
      inputText = ''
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
  let searchFocused = false
  let inputEl: HTMLInputElement | undefined
  let fileInput: HTMLInputElement | undefined

  let traceRequest = 0

  function clear () {
    debouncedSearch.cancel()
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

  function onSearchKeydown (e: KeyboardEvent) {
    if (e.key === 'Enter') {
      e.preventDefault()
      updateName()
      if (e.currentTarget instanceof HTMLElement) e.currentTarget.blur()
    } else if (e.key === 'Escape') {
      e.preventDefault()
      cancelSearch()
    }
  }

  function cancelSearch () {
    debouncedSearch.cancel()
    inputText = ''
    updateName()
    searchFocused = false
    if (inputEl) inputEl.blur()
    else if (document.activeElement instanceof HTMLInputElement) document.activeElement.blur()
  }

  function clearSearchText () {
    debouncedSearch.cancel()
    inputText = ''
    updateName()
    inputEl?.focus()
  }

  $: modernSearch = $settings.tabDesigns.search === 'modern' && !$settings.legacyUI

  function toggleFilters () {
    if (!modernSearch) return
    $settings.searchFiltersOpen = !$settings.searchFiltersOpen
  }

  $: searchChanged(search)

  $: lastestQuery = media[media.length - 1]
  $: hasNextPage = $lastestQuery?.data?.Page?.pageInfo?.hasNextPage

  $: activeFilters = (search.genres?.length ?? 0) +
    (search.years?.length ?? 0) +
    (search.seasons?.length ?? 0) +
    (search.formats?.length ?? 0) +
    (search.status?.length ?? 0) +
    (search.onList?.length ?? 0) +
    (search.ids?.length ? 1 : 0)

  $: showFilters = !modernSearch || $settings.searchFiltersOpen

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
</script>

<svelte:window on:drop={resetImageDrag} on:dragend={resetImageDrag} />

<div class='flex flex-col h-full overflow-y-auto overflow-x-clip md:-ml-14 md:pl-14 min-w-0 grow supports-[anchor-scope:--card]:relative'
  use:dragScroll use:infiniteScroll
  on:dragenter={onImageDragEnter}
  on:dragover={onImageDragOver}
  on:dragleave={onImageDragLeave}
  on:drop={onImageDrop}>
  <div class={cn(
    'sticky top-0 z-20 shrink-0 overflow-clip px-3 pb-3 pt-4 sm:px-10',
    modernSearch
      ? 'bg-gradient-to-b from-background/90 via-background/70 to-transparent backdrop-blur-md'
      : 'border-b border-border/40 bg-background/85 backdrop-blur-xl'
  )}>
    <div class={cn(
      'mx-auto flex max-w-5xl flex-col gap-3',
      modernSearch && 'relative isolate rounded-[1.75rem] p-3.5 sm:p-4'
    )}>
      {#if modernSearch}
        <GlassBackdrop className='bg-popover/60' />
      {/if}
      {#if !modernSearch}
        <div class='relative flex w-full min-w-0 items-center'>
          <Input
            class='h-11 pl-9'
            placeholder='Search anime…'
            id='animeName'
            type='text'
            aria-label='Anime title'
            autocomplete='off'
            on:input={handleInput}
            on:blur={updateName}
            on:keydown={onSearchKeydown}
            bind:value={inputText} />
          <MagnifyingGlass class='pointer-events-none absolute left-3 z-10 h-4 w-4 shrink-0 text-muted-foreground opacity-50' />
        </div>
      {:else}
        <!-- Liquid Glass expanding optical search capsule -->
        <div class='flex w-full items-center justify-center'>
          <Glass
            material='clear'
            class={cn(
              'search-bar group flex w-full items-center gap-3 rounded-full px-4 transition-[height,max-width] duration-300',
              searchFocused || inputText
                ? 'h-13 max-w-4xl ring-2 ring-primary/30'
                : 'h-12 max-w-2xl'
            )}>
            <div class={cn(
              'grid size-7 shrink-0 place-items-center rounded-full transition-colors duration-200',
              searchFocused ? 'bg-primary/20 text-primary' : 'text-muted-foreground'
            )}>
              <MagnifyingGlass class={cn('search-bar-icon h-4 w-4 shrink-0', searchFocused && 'scale-110')} />
            </div>
            <input
              bind:this={inputEl}
              bind:value={inputText}
              on:input={handleInput}
              on:focus={() => { searchFocused = true }}
              on:blur={() => { updateName(); searchFocused = false }}
              on:keydown={onSearchKeydown}
              id='animeName'
              type='text'
              autocomplete='off'
              aria-label='Anime title'
              placeholder='Search anime, genres, or drop a screenshot…'
              class='h-full min-w-0 flex-1 border-0 bg-transparent px-0 text-base font-medium shadow-none outline-hidden placeholder:text-muted-foreground/70' />
            {#if inputText}
              <button
                type='button'
                aria-label='Clear search text'
                class='search-bar-clear grid size-7 shrink-0 place-items-center rounded-full bg-foreground/10 text-muted-foreground hover:scale-105 hover:bg-destructive/20 hover:text-destructive'
                on:click={clearSearchText}>
                <X size={14} />
              </button>
            {/if}
            {#if searchFocused || inputText}
              <span class='h-5 w-px shrink-0 bg-white/15' />
              <button
                type='button'
                class='shrink-0 rounded-full px-2.5 py-1 text-xs font-semibold text-primary transition-colors hover:bg-primary/15'
                on:mousedown|preventDefault
                on:click={cancelSearch}>
                Cancel
              </button>
            {/if}
          </Glass>
        </div>
      {/if}

      <!-- Action row -->
      <div class='flex flex-wrap items-center gap-2 md:px-1'>
        {#if modernSearch}
          <Glass
            as='button'
            type='button'
            material={$settings.searchFiltersOpen || activeFilters ? 'tinted' : 'clear'}
            class={cn(
              'inline-flex h-8 items-center gap-1.5 rounded-full px-3 text-xs font-semibold',
              $settings.searchFiltersOpen || activeFilters ? 'bg-primary/25 text-foreground' : 'text-foreground/85'
            )}
            aria-label={activeFilters ? `Filters, ${activeFilters} active` : 'Filters'}
            aria-expanded={$settings.searchFiltersOpen}
            aria-controls='search-filters-panel'
            on:click={toggleFilters}>
            <SlidersHorizontal size={13} />
            Filters
            {#if activeFilters}
              <Glass as='span' material='tinted' class='bg-primary text-primary-foreground grid h-4 min-w-4 place-items-center rounded-full px-1 text-[10px] font-bold' aria-hidden='true'>{activeFilters}</Glass>
            {/if}
            <ChevronDown size={13} class={cn('search-chevron', $settings.searchFiltersOpen && 'rotate-180')} />
          </Glass>
          <Glass
            as='button'
            type='button'
            class='inline-flex h-8 items-center gap-1.5 rounded-full px-3 text-xs font-semibold text-foreground/85'
            aria-label='Search by image'
            on:click={() => fileInput?.click()}>
            <FileImage class='h-3.5 w-3.5' />
            Image
          </Glass>
          <Glass
            as='button'
            type='button'
            on:click={clear}
            disabled={empty(search) && !inputText && !trace}
            class='animated-icon inline-flex h-8 items-center gap-1.5 rounded-full px-3 text-xs font-semibold text-foreground/85 disabled:pointer-events-none disabled:opacity-40'
            aria-label='Clear filters'>
            <Trash class={cn('size-3.5', empty(search) && !inputText && !trace ? 'text-muted-foreground opacity-50' : 'text-sky-400')} />
            Clear
          </Glass>
        {:else}
          <Button
            variant='outline'
            size='sm'
            class='gap-1.5'
            aria-label='Search by image'
            on:click={() => fileInput?.click()}>
            <FileImage class='h-3.5 w-3.5' />
            Image
          </Button>
          <Button
            variant='outline'
            size='sm'
            on:click={clear}
            disabled={empty(search) && !inputText && !trace}
            class='animated-icon gap-1.5'
            aria-label='Clear filters'>
            <Trash class={cn('size-3.5', empty(search) && !inputText && !trace ? 'text-muted-foreground opacity-50' : 'text-blue-400')} />
            Clear
          </Button>
        {/if}
        <input
          bind:this={fileInput}
          type='file'
          class='hidden'
          id='search-image'
          accept='image/*'
          on:input|preventDefault|stopPropagation={imagePicker} />
        {#if modernSearch}
          <div class='ml-auto hidden truncate text-xs text-muted-foreground sm:block'>
            {#if search.name}
              Searching for <span class='font-semibold text-foreground'>“{search.name}”</span>
            {:else}
              Discover your next anime
            {/if}
          </div>
        {/if}
      </div>

      <!-- Collapsible filters -->
      <div
        id='search-filters-panel'
        class={cn(
          'search-filters-panel grid',
          showFilters ? 'grid-rows-[1fr] opacity-100' : 'pointer-events-none grid-rows-[0fr] opacity-0'
        )}
        aria-hidden={!showFilters}
        inert={!showFilters ? true : undefined}>
        <div class='overflow-hidden'>
          <div class='grid gap-2 pb-1 pt-1 sm:grid-cols-2 md:grid-cols-3 xl:grid-cols-4'>
            <div class={cn('flex min-w-0 flex-col gap-1 p-2.5', modernSearch ? 'relative isolate rounded-2xl' : 'panel')}>
              {#if modernSearch}<GlassBackdrop className='bg-popover/50' />{/if}
              <div class='text-[11px] font-bold uppercase tracking-wide text-muted-foreground'>Genres</div>
              <ComboBox {groups} multiple={true} bind:value={search.genres} class='w-full' ariaLabel='Genres' />
            </div>
            <div class={cn('flex min-w-0 flex-col gap-1 p-2.5', modernSearch ? 'relative isolate rounded-2xl' : 'panel')}>
              {#if modernSearch}<GlassBackdrop className='bg-popover/50' />{/if}
              <div class='text-[11px] font-bold uppercase tracking-wide text-muted-foreground'>Year</div>
              <ComboBox items={years} bind:value={search.years} class='w-full' ariaLabel='Year' />
            </div>
            <div class={cn('flex min-w-0 flex-col gap-1 p-2.5', modernSearch ? 'relative isolate rounded-2xl' : 'panel')}>
              {#if modernSearch}<GlassBackdrop className='bg-popover/50' />{/if}
              <div class='text-[11px] font-bold uppercase tracking-wide text-muted-foreground'>Season</div>
              <ComboBox items={seasons} bind:value={search.seasons} class='w-full' ariaLabel='Season' />
            </div>
            <div class={cn('flex min-w-0 flex-col gap-1 p-2.5', modernSearch ? 'relative isolate rounded-2xl' : 'panel')}>
              {#if modernSearch}<GlassBackdrop className='bg-popover/50' />{/if}
              <div class='text-[11px] font-bold uppercase tracking-wide text-muted-foreground'>Formats</div>
              <ComboBox items={formats} multiple={true} bind:value={search.formats} class='w-full' ariaLabel='Formats' />
            </div>
            <div class={cn('flex min-w-0 flex-col gap-1 p-2.5', modernSearch ? 'relative isolate rounded-2xl' : 'panel')}>
              {#if modernSearch}<GlassBackdrop className='bg-popover/50' />{/if}
              <div class='text-[11px] font-bold uppercase tracking-wide text-muted-foreground'>Status</div>
              <ComboBox items={status} multiple={true} bind:value={search.status} class='w-full' ariaLabel='Status' />
            </div>
            <div class={cn('flex min-w-0 flex-col gap-1 p-2.5', modernSearch ? 'relative isolate rounded-2xl' : 'panel')}>
              {#if modernSearch}<GlassBackdrop className='bg-popover/50' />{/if}
              <div class='text-[11px] font-bold uppercase tracking-wide text-muted-foreground'>Sort</div>
              <ComboBox items={sort} bind:value={search.sort} class='w-full' placeholder='Accuracy' ariaLabel='Sort' />
            </div>
            {#if $viewer?.viewer?.id}
              <div class={cn('flex min-w-0 flex-col gap-1 p-2.5', modernSearch ? 'relative isolate rounded-2xl' : 'panel')}>
                {#if modernSearch}<GlassBackdrop className='bg-popover/50' />{/if}
                <div class='text-[11px] font-bold uppercase tracking-wide text-muted-foreground'>My List</div>
                <ComboBox items={onlist} bind:value={search.onList} class='w-full' placeholder='List' ariaLabel='My list' />
              </div>
            {/if}
          </div>
        </div>
      </div>

      <!-- Active filter chips stay visible and removable while filters are collapsed -->
      {#if list(search).length}
        <div class='flex min-h-7 flex-row flex-wrap gap-1.5 px-1 pb-0.5'>
          {#each list(search) as item, i (`${item}-${i}`)}
            <button
              type='button'
              class={cn(
                modernSearch
                  ? 'relative isolate inline-flex items-center rounded-full px-3 py-1 text-xs font-semibold transition-all hover:brightness-110'
                  : cn(badgeVariants(), 'mx-0.5 my-0.5'),
                'group text-nowrap capitalize'
              )}
              aria-label={`Remove ${item} filter`}
              use:click={() => remove(item)}>
              {#if modernSearch}<GlassBackdrop className='bg-primary/20' />{/if}
              {item}
              <span class='ml-0 hidden w-0 opacity-0 transition-[width,margin,opacity,display] group-select:ml-2 group-select:block group-select:w-auto group-select:opacity-100 [transition-behavior:allow-discrete]'>
                <X size={12} />
              </span>
            </button>
          {/each}
        </div>
      {/if}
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
      <div class='relative isolate flex w-full max-w-md flex-col items-center gap-3 overflow-hidden rounded-3xl border-2 border-dashed border-primary/50 px-8 py-10 text-center shadow-2xl'>
        <GlassBackdrop className='bg-popover/70' />
        <div class='flex size-14 items-center justify-center rounded-2xl bg-primary/15 text-primary'>
          <FileImage class='size-7' />
        </div>
        <div class='text-lg font-bold'>Drop image to search</div>
        <div class='text-sm text-muted-foreground'>We'll find the anime from that screenshot.</div>
      </div>
    </div>
  {/if}
</div>
