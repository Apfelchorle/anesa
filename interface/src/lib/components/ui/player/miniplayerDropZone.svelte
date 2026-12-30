<script lang='ts'>
  import Trash from '@lucide/svelte/icons/trash-2'
  import { backIn, backOut } from 'svelte/easing'
  import { fly } from 'svelte/transition'

  import GlassBackdrop from '#lib/components/ui/liquid-glass/GlassBackdrop.svelte'

  /** True while the dragged miniplayer is over the target. */
  export let armed = false
  /** The visible drop circle, used by the parent for hit testing. */
  export let target: HTMLDivElement | undefined = undefined
</script>

<div class='drop-zone' aria-hidden='true' in:fly={{ y: 120, duration: 420, easing: backOut }} out:fly={{ y: 120, duration: 260, easing: backIn }}>
  <div class='drop-target' class:armed bind:this={target}>
    <span class='ripple' />
    <span class='ripple delayed' />
    <div class='blob isolate'>
      <GlassBackdrop />
      <Trash size={28} />
    </div>
  </div>
</div>

<style>
  .drop-zone {
    position: fixed;
    left: 0;
    right: 0;
    bottom: calc(2rem + env(safe-area-inset-bottom, 0px));
    z-index: 60;
    display: flex;
    justify-content: center;
    pointer-events: none;
  }

  .drop-target {
    position: relative;
    width: 4.5rem;
    height: 4.5rem;
    transition: scale 450ms cubic-bezier(0.34, 1.8, 0.5, 1);
  }

  .blob {
    position: relative;
    isolation: isolate;
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    border-radius: 50%;
    color: var(--foreground);
    transition: background-color 200ms, color 200ms;
    animation: call 1.3s ease-in-out infinite;
  }

  .ripple {
    position: absolute;
    inset: 0;
    border-radius: 50%;
    border: 2px solid var(--destructive);
    animation: ripple 1.3s ease-out infinite;
  }

  .delayed {
    animation-delay: 0.65s;
  }

  .armed {
    scale: 1.35;
  }

  .armed .blob {
    background: color-mix(in srgb, var(--destructive) 85%, transparent);
    color: var(--destructive-foreground);
    animation: slime 0.6s ease-in-out infinite;
  }

  /* Breathing pulse with a liquid squash and stretch. */
  @keyframes call {
    0%, 100% { scale: 1; border-radius: 50%; }
    30% { scale: 1.16 1.08; border-radius: 46% 54% 52% 48% / 55% 52% 48% 45%; }
    55% { scale: 0.96 1.04; border-radius: 53% 47% 45% 55% / 47% 45% 55% 53%; }
  }

  @keyframes slime {
    0%, 100% { border-radius: 42% 58% 55% 45% / 52% 44% 56% 48%; rotate: -4deg; }
    50% { border-radius: 58% 42% 44% 56% / 45% 56% 44% 55%; rotate: 4deg; }
  }

  @keyframes ripple {
    from { scale: 1; opacity: 0.8; }
    to { scale: 1.9; opacity: 0; }
  }

  @media (prefers-reduced-motion: reduce) {
    .drop-target { transition: none; }
    .blob, .armed .blob, .ripple { animation: none; }
    .ripple { opacity: 0; }
  }

  :global(.legacy-ui) .blob,
  :global(.legacy-ui) .ripple {
    animation: none;
  }

  :global(.legacy-ui) .ripple {
    opacity: 0;
  }
</style>
