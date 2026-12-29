<script lang='ts'>
  import BookOpen from '@lucide/svelte/icons/book-open'
  import ChevronDown from '@lucide/svelte/icons/chevron-down'
  import SlidersHorizontal from '@lucide/svelte/icons/sliders-horizontal'
  import X from '@lucide/svelte/icons/x'
  import { onDestroy, tick } from 'svelte'
  import MagnifyingGlass from 'svelte-radix/MagnifyingGlass.svelte'

  import { genres, genresSet, tags, years, formats, status, sort, onlist } from './values'

  import type { Search } from '#lib/modules/anilist/queries'
  import type { VariablesOf } from 'gql.tada'

  import { page } from '#lib/app-state'
  import { Trash } from '#lib/components/icons/animated'
  import { badgeVariants } from '#lib/components/ui/badge'
  import { Button } from '#lib/components/ui/button'
  import { QueryCard } from '#lib/components/ui/cards'
  import { ComboBox } from '#lib/components/ui/combobox'
  import { Input, type FormInputEvent } from '#lib/components/ui/input'
  import { client } from '#lib/modules/anilist'
  import { dragScroll } from '#lib/modules/navigate'
  import { settings } from '#lib/modules/settings'
  import { cn, debounce, sleep } from '#lib/utils'
  import { replaceState } from '$app/navigation'

  const groups = [
    { group: 'Genres', items: genres },
    { group: 'Tags', items: tags }
  ]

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
      formats: formats.filter(f => (variables.format ?? []).includes(f.value)) as format[],
      status: status.filter(s => (variables.status ?? []).includes(s.value)) as format[],
      sort: sort.filter(s => s.value === (variables.sort?.[0] ?? '')) as format[]
    }
  }

  let search = variablesToSearch($page.state.search) ?? {
    name: '',
    genres: [] as format[],
    years: [] as format[],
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

  function clear () {
    debouncedSearch.cancel()
    search = {
      name: '',
      genres: [],
      years: [],
      formats: [],
      status: [],
      sort: [],
      ids: undefined,
      onList: []
    }
    inputText = ''
    pageNumber = 1
  }

  let media: Array<ReturnType<typeof client.search>> = []

  onDestroy(clear)

  function searchChanged (s: typeof search) {
    pageNumber = 1
    media = [searchQuery(filterEmpty(s), 1)]
  }

  function searchQuery (filter: Partial<typeof search>, pageIndex: number) {
    const genre = filter.genres?.filter(s => genresSet.has(s.value)).map(g => g.value)
    const tag = filter.genres?.filter(s => !genresSet.has(s.value)).map(g => g.value)

    const variables: VariablesOf<typeof Search> = {
      page: pageIndex,
      ids: filter.ids,
      search: filter.name,
      type: 'MANGA',
      onList: filter.onList?.[0]?.value === 'true' ? true : filter.onList?.[0]?.value === 'false' ? false : undefined,
      genre: genre?.length ? genre : undefined,
      tag: tag?.length ? tag : undefined,
      seasonYear: filter.years?.length ? parseInt(filter.years[0]!.value) : undefined,
      format: filter.formats?.length ? filter.formats.map(f => f.value) as VariablesOf<typeof Search>['format'] : undefined,
      status: filter.status?.length ? filter.status.map(s => s.value) as VariablesOf<typeof Search>['status'] : undefined,
      sort: [(filter.sort?.[0]?.value ?? 'SEARCH_MATCH')] as VariablesOf<typeof Search>['sort']
    }

    tick().then(() => replaceState(location.href, { ...$page.state, search: variables }))

    return client.search(variables)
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

  function toggleFilters () {
    if ($settings.legacyUI) return
    $settings.searchFiltersOpen = !$settings.searchFiltersOpen
  }

  $: searchChanged(search)

  $: lastestQuery = media[media.length - 1]
  $: hasNextPage = $lastestQuery?.data?.Page?.pageInfo?.hasNextPage

  $: activeFilters = (search.genres?.length ?? 0) +
    (search.years?.length ?? 0) +
    (search.formats?.length ?? 0) +
    (search.status?.length ?? 0) +
    (search.onList?.length ?? 0) +
    (search.ids?.length ? 1 : 0)

  $: showFilters = $settings.legacyUI || $settings.searchFiltersOpen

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

<svelte:head>
  <title>Manga · Anesa</title>
</svelte:head>

<div class='flex flex-col h-full overflow-y-auto overflow-x-clip md:-ml-14 md:pl-14 min-w-0 grow supports-[anchor-scope:--card]:relative' use:dragScroll use:infiniteScroll>
  <div class='sticky top-0 z-20 shrink-0 overflow-clip border-b border-border/40 bg-background/85 px-3 pb-3 pt-4 backdrop-blur-xl sm:px-10'>
    <div class='mx-auto flex max-w-5xl flex-col gap-2.5'>
      <div class='flex items-center gap-2.5 px-0.5'>
        <span class='glass-soft flex size-9 items-center justify-center rounded-xl text-primary'>
          <BookOpen class='size-5' />
        </span>
        <div class='min-w-0'>
          <h1 class='text-xl font-black leading-tight tracking-tight'>Manga</h1>
          <p class='text-xs text-muted-foreground'>Discover your next read</p>
        </div>
      </div>

      {#if $settings.legacyUI}
        <div class='relative flex w-full min-w-0 items-center'>
          <Input
            class='h-11 pl-9'
            placeholder='Search manga…'
            id='mangaName'
            type='text'
            aria-label='Manga title'
            autocomplete='off'
            on:input={handleInput}
            on:blur={updateName}
            on:keydown={onSearchKeydown}
            bind:value={inputText} />
          <MagnifyingGlass class='pointer-events-none absolute left-3 z-10 h-4 w-4 shrink-0 text-muted-foreground opacity-50' />
        </div>
      {:else}
        <!-- iOS-style expanding search bar -->
        <div class='flex w-full items-center justify-center'>
          <div class={cn(
            'search-bar glass group relative flex w-full items-center gap-2.5 rounded-full border px-4',
            searchFocused || inputText
              ? 'h-12 max-w-3xl border-primary/50 bg-background/75 shadow-lg shadow-primary/15 ring-2 ring-primary/20'
              : 'h-11 max-w-xl bg-muted/45 hover:border-border hover:bg-muted/65'
          )}>
            <MagnifyingGlass class={cn(
              'search-bar-icon h-4 w-4 shrink-0',
              searchFocused ? 'scale-110 text-primary' : 'text-muted-foreground opacity-70'
            )} />
            <input
              bind:this={inputEl}
              bind:value={inputText}
              on:input={handleInput}
              on:focus={() => { searchFocused = true }}
              on:blur={() => { updateName(); searchFocused = false }}
              on:keydown={onSearchKeydown}
              id='mangaName'
              type='text'
              autocomplete='off'
              aria-label='Manga title'
              placeholder='Search manga…'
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
              <span class='h-5 w-px shrink-0 bg-border/80' />
              <button
                type='button'
                class='shrink-0 rounded-full px-1.5 py-1 text-sm font-semibold text-primary transition-colors hover:text-primary/80'
                on:mousedown|preventDefault
                on:click={cancelSearch}>
                Cancel
              </button>
            {/if}
          </div>
        </div>
      {/if}

      <!-- Action row -->
      <div class='flex flex-wrap items-center gap-2 md:px-1.5'>
        {#if !$settings.legacyUI}
          <Button
            variant='outline'
            size='sm'
            class={cn(
              'gap-1.5 rounded-full',
              $settings.searchFiltersOpen && 'border-primary/40 bg-primary/10 text-primary hover:bg-primary/15'
            )}
            aria-label={activeFilters ? `Filters, ${activeFilters} active` : 'Filters'}
            aria-expanded={$settings.searchFiltersOpen}
            aria-controls='manga-filters-panel'
            on:click={toggleFilters}>
            <SlidersHorizontal size={14} />
            Filters
            {#if activeFilters}
              <span class='grid h-4 min-w-4 place-items-center rounded-full bg-primary px-1 text-[10px] font-bold text-primary-foreground' aria-hidden='true'>{activeFilters}</span>
            {/if}
            <ChevronDown size={14} class={cn('search-chevron', $settings.searchFiltersOpen && 'rotate-180')} />
          </Button>
        {/if}
        <Button
          variant='outline'
          size='sm'
          on:click={clear}
          disabled={empty(search) && !inputText}
          class={cn('animated-icon gap-1.5', !$settings.legacyUI && 'rounded-full')}
          aria-label='Clear filters'>
          <Trash class={cn('size-3.5', empty(search) && !inputText ? 'text-muted-foreground opacity-50' : 'text-blue-400')} />
          Clear
        </Button>
        {#if !$settings.legacyUI}
          <div class='ml-auto hidden truncate text-xs text-muted-foreground sm:block'>
            {#if search.name}
              Searching for <span class='font-semibold text-foreground'>“{search.name}”</span>
            {:else}
              Browse manga
            {/if}
          </div>
        {/if}
      </div>

      <!-- Collapsible filters -->
      <div
        id='manga-filters-panel'
        class={cn(
          'search-filters-panel grid',
          showFilters ? 'grid-rows-[1fr] opacity-100' : 'pointer-events-none grid-rows-[0fr] opacity-0'
        )}
        aria-hidden={!showFilters}
        inert={!showFilters ? true : undefined}>
        <div class='overflow-hidden'>
          <div class='grid gap-2 pb-1 pt-1 sm:grid-cols-2 md:grid-cols-3 xl:grid-cols-4'>
            <div class='panel flex min-w-0 flex-col gap-1 p-2'>
              <div class='text-[11px] font-bold uppercase tracking-wide text-muted-foreground'>Genres</div>
              <ComboBox {groups} multiple={true} bind:value={search.genres} class='w-full' ariaLabel='Genres' />
            </div>
            <div class='panel flex min-w-0 flex-col gap-1 p-2'>
              <div class='text-[11px] font-bold uppercase tracking-wide text-muted-foreground'>Year</div>
              <ComboBox items={years} bind:value={search.years} class='w-full' ariaLabel='Year' />
            </div>
            <div class='panel flex min-w-0 flex-col gap-1 p-2'>
              <div class='text-[11px] font-bold uppercase tracking-wide text-muted-foreground'>Formats</div>
              <ComboBox items={formats} multiple={true} bind:value={search.formats} class='w-full' ariaLabel='Formats' />
            </div>
            <div class='panel flex min-w-0 flex-col gap-1 p-2'>
              <div class='text-[11px] font-bold uppercase tracking-wide text-muted-foreground'>Status</div>
              <ComboBox items={status} multiple={true} bind:value={search.status} class='w-full' ariaLabel='Status' />
            </div>
            <div class='panel flex min-w-0 flex-col gap-1 p-2'>
              <div class='text-[11px] font-bold uppercase tracking-wide text-muted-foreground'>Sort</div>
              <ComboBox items={sort} bind:value={search.sort} class='w-full' placeholder='Accuracy' ariaLabel='Sort' />
            </div>
            {#if $viewer?.viewer?.id}
              <div class='panel flex min-w-0 flex-col gap-1 p-2'>
                <div class='text-[11px] font-bold uppercase tracking-wide text-muted-foreground'>My List</div>
                <ComboBox items={onlist} bind:value={search.onList} class='w-full' placeholder='List' ariaLabel='My list' />
              </div>
            {/if}
          </div>
        </div>
      </div>

      <!-- Active filter chips stay visible and removable while filters are collapsed -->
      {#if list(search).length}
        <div class='flex min-h-7 flex-row flex-wrap px-1 pb-0.5'>
          {#each list(search) as item, i (`${item}-${i}`)}
            <button
              type='button'
              class={cn(badgeVariants(), 'group mx-1.5 my-1 text-nowrap capitalize')}
              aria-label={`Remove ${item} filter`}
              on:click={() => remove(item)}>
              {item}
              <span class='ml-0 hidden w-0 opacity-0 transition-[width,margin,opacity,display] group-hover:ml-2 group-hover:block group-hover:w-auto group-hover:opacity-100 [transition-behavior:allow-discrete]'>
                <X size={12} />
              </span>
            </button>
          {/each}
        </div>
      {/if}
    </div>
  </div>

  <div class='md:px-7 pointer-events-auto grid justify-center grid-cols-[repeat(auto-fill,minmax(184px,max-content))]'>
    {#each media as query, i (i)}
      <QueryCard {query} />
    {/each}
  </div>
</div>
