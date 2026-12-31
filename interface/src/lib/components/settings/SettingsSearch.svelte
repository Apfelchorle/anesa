<script lang='ts'>
  import { onDestroy, tick } from 'svelte'
  import { scale } from 'svelte/transition'

  import { searchIndex } from './searchIndex'

  import { page } from '#lib/app-state'
  import { Search } from '#lib/components/icons/animated'
  import { Button } from '#lib/components/ui/button'
  import { Input } from '#lib/components/ui/input'
  import { searchCards, settingsFilter, settingsTarget, type SettingEntry } from '#lib/modules/settings/search'
  import { goto } from '$app/navigation'

  let query = ''
  let selected = 0
  let expanded = false
  let field: HTMLDivElement

  async function show () {
    expanded = true
    await tick()
    field.querySelector('input')?.focus()
  }

  function hide () {
    query = ''
    expanded = false
  }

  function handleShortcut (event: KeyboardEvent) {
    // by physical key: Option+F types a different character on macOS
    if (!event.altKey || event.ctrlKey || event.metaKey || event.code !== 'KeyF') return
    event.preventDefault()
    show()
  }

  // an empty box folds away once it is left
  function handleFocusOut (event: FocusEvent) {
    // opening removes the focused button, which also fires this. only the box may fold it
    if (!(event.target instanceof HTMLInputElement)) return
    if (!query.trim() && !field.contains(event.relatedTarget as Node | null)) expanded = false
  }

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
    hide()
    if (entry.route !== route) await goto(entry.route)
    settingsTarget.set(entry.card)
  }

  function handleKeydown (event: KeyboardEvent) {
    if (event.key === 'Escape') {
      hide()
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

<svelte:window on:keydown={handleShortcut} />

<div class='relative mx-auto mb-3 flex w-full max-w-[1440px] justify-end' bind:this={field} on:focusout={handleFocusOut}>
  {#if expanded}
    <div class='w-full max-w-sm origin-right' transition:scale={{ start: 0.6, duration: 200 }}>
      <Input type='search' placeholder='Search settings' aria-label='Search settings' bind:value={query} on:keydown={handleKeydown} />
    </div>
  {:else}
    <Button variant='ghost' size='icon' class='animated-icon rounded-full' aria-label='Search settings (Alt+F)' title='Search settings (Alt+F)' on:click={show}>
      <Search size={18} />
    </Button>
  {/if}
  {#if query.trim()}
    <div class='panel absolute right-0 w-full max-w-xl top-full z-40 mt-1 max-h-[50vh] overflow-y-auto bg-popover p-2'>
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
