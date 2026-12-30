<script lang='ts'>
  import { onDestroy } from 'svelte'

  import { searchIndex } from './searchIndex'

  import { page } from '#lib/app-state'
  import { Input } from '#lib/components/ui/input'
  import { searchCards, settingsFilter, settingsTarget, type SettingEntry } from '#lib/modules/settings/search'
  import { goto } from '$app/navigation'

  let query = ''
  let selected = 0

  $: results = searchCards(searchIndex, query)
  $: if (query !== undefined) selected = 0
  // grouped by page, with the pages in the order of their best match
  $: groups = [...new Set(results.map(r => r.section))].map(section => ({ section, entries: results.filter(r => r.section === section) }))
  $: ordered = groups.flatMap(g => g.entries)

  $: route = `/#${$page.route.id ?? ''}`
  $: here = results.filter(r => r.route === route)
  $: settingsFilter.set(here.length ? new Set(here.map(r => r.card)) : null)

  onDestroy(() => settingsFilter.set(null))

  async function open (entry: SettingEntry) {
    query = ''
    if (entry.route !== route) await goto(entry.route)
    settingsTarget.set(entry.card)
  }

  function handleKeydown (event: KeyboardEvent) {
    if (event.key === 'Escape') {
      query = ''
    } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
      if (!ordered.length) return
      event.preventDefault()
      event.stopPropagation()
      selected = (selected + (event.key === 'ArrowDown' ? 1 : -1) + ordered.length) % ordered.length
    } else if (event.key === 'Enter' && ordered[selected]) {
      event.preventDefault()
      open(ordered[selected]!)
    }
  }
</script>

<div class='relative mx-auto mb-3 w-full max-w-[1440px]'>
  <Input type='search' placeholder='Search settings' aria-label='Search settings' bind:value={query} on:keydown={handleKeydown} />
  {#if query.trim()}
    <div class='panel absolute inset-x-0 top-full z-40 mt-1 max-h-[50vh] overflow-y-auto bg-popover p-2'>
      {#each groups as { section, entries } (section)}
        <div class='px-2 pt-2 text-xs font-bold uppercase tracking-wide text-muted-foreground'>{section}</div>
        {#each entries as entry (entry.id)}
          <button type='button' class='block w-full rounded-lg px-2 py-1.5 text-left hover:bg-foreground/10' class:ring-1={ordered[selected] === entry} on:click={() => open(entry)}>
            <span class='block text-sm font-semibold'>{entry.title}</span>
            <span class='line-clamp-1 text-xs text-muted-foreground'>{entry.description}</span>
          </button>
        {/each}
      {:else}
        <p class='p-4 text-center text-sm text-muted-foreground'>No settings match.</p>
      {/each}
    </div>
  {/if}
</div>
