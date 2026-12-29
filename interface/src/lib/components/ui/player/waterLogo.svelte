<script lang='ts'>
  // A grey copy of the logo that fills with "water", bringing its colours back from the bottom up.
  export let src: string
  export let alt: string
  // 0 to 1. leave unset to fill slowly on its own
  export let level: number | undefined = undefined
  // how long the automatic fill has already been running, in ms
  export let elapsed = 0

  let className = ''
  export { className as class }

  const delay = -elapsed
</script>

<div class='grid place-items-center'>
  <img {src} alt='' class='col-start-1 row-start-1 select-none object-contain opacity-35 grayscale {className}' />
  <img {src} {alt} class='water col-start-1 row-start-1 select-none object-contain {className}' class:auto={level === undefined}
    style={level === undefined ? `--delay: ${delay}ms` : `--level: ${level * 100}%`} />
</div>

<style>
  @property --level {
    syntax: '<percentage>';
    inherits: false;
    initial-value: 0%;
  }

  @property --wave {
    syntax: '<length>';
    inherits: false;
    initial-value: 0px;
  }

  /* the mask is twice as tall as the logo, with a wavy water line halfway. moving it up raises the water */
  .water {
    --mask: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 100 200' preserveAspectRatio='none'%3E%3Cpath d='M0 100C17 95 33 95 50 100S83 105 100 100V200H0Z'/%3E%3C/svg%3E");
    -webkit-mask: var(--mask) var(--wave) var(--level) / 140px 200% repeat-x;
    mask: var(--mask) var(--wave) var(--level) / 140px 200% repeat-x;
    transition: --level 400ms ease-out;
    animation: wave 1.8s linear infinite;
  }

  .water.auto {
    animation:
      wave 1.8s linear infinite,
      rise 18s cubic-bezier(0.25, 0.6, 0.35, 1) var(--delay) forwards;
  }

  @keyframes wave {
    to { --wave: 140px; }
  }

  @keyframes rise {
    to { --level: 94%; }
  }

  @media (prefers-reduced-motion: reduce) {
    .water {
      animation: none;
    }

    .water.auto {
      animation: rise 18s ease-out var(--delay) forwards;
    }
  }
</style>
