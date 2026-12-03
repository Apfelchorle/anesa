<script lang='ts'>
  export let title = 'Not supported yet'
  export let detail = ''
</script>

<div class='rounded-md border border-amber-500/30 bg-amber-500/10 px-4 py-3 text-xs text-amber-200'>
  <span class='font-bold'>{title}.</span>
  {#if detail}
    <span class='text-amber-200/80'> {detail}</span>
  {/if}
</div>
