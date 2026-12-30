<script lang='ts'>
  import { Button as ButtonPrimitive } from 'bits-ui'

  import Glass from '../liquid-glass/Glass.svelte'
  import GlassBackdrop from '../liquid-glass/GlassBackdrop.svelte'

  import { type Props, buttonVariants } from './index.js'

  import { settings } from '#lib/modules/settings'
  import { cn } from '#lib/utils'

  type $$Props = Props

  let className: $$Props['class'] = ''
  export let variant: $$Props['variant'] = 'default'
  export let size: $$Props['size'] = 'default'
  export let builders: $$Props['builders'] = []
  export { className as class }

  // Buttons are Liquid Glass controls unless the legacy UI or a bits-ui builder (tooltip,
  // dialog trigger, etc.) needs to own the underlying element.
  $: modern = !$settings.legacyUI
  $: useGlass = modern && !builders?.length && variant !== 'link'
  $: useGlassBackdrop = modern && !!builders?.length && variant !== 'link'
  $: href = ($$restProps as Record<string, unknown>).href

  const sizeClasses: Record<string, string> = {
    default: 'h-10 px-4 py-2',
    sm: 'h-9 px-3 text-xs',
    xs: 'h-8 px-2.5 text-xs',
    lg: 'h-12 px-8 text-base',
    icon: 'size-10',
    'icon-sm': 'size-8 text-xs',
    'icon-lg': 'size-12 px-8'
  }

  const tintClasses: Record<string, string> = {
    default: 'bg-primary text-primary-foreground',
    destructive: 'bg-destructive text-destructive-foreground',
    outline: 'text-foreground',
    secondary: 'bg-secondary text-secondary-foreground',
    ghost: 'text-foreground'
  }

  const tintTextClasses: Record<string, string> = {
    default: 'text-primary-foreground',
    destructive: 'text-destructive-foreground',
    outline: 'text-foreground',
    secondary: 'text-secondary-foreground',
    ghost: 'text-foreground'
  }

  const tintBackgrounds: Record<string, string> = {
    default: 'bg-primary',
    destructive: 'bg-destructive',
    outline: '',
    secondary: 'bg-secondary',
    ghost: ''
  }

  $: glassClass = cn(
    'inline-flex shrink-0 cursor-pointer items-center justify-center gap-2 whitespace-nowrap rounded-full text-sm font-medium outline-none select-none focus-visible:ring-2 focus-visible:ring-[#3291FF] disabled:pointer-events-none disabled:opacity-50 [&_svg]:shrink-0',
    sizeClasses[size ?? 'default'],
    tintClasses[variant ?? 'default'],
    className
  )

  // bits-ui triggers must own the real element, so a real glass layer sits inside them instead.
  // Any explicit `bg-*` colour on the button becomes the tint sampled by that layer.
  function splitBackground (value: string | undefined) {
    const tokens = (value ?? '').split(/\s+/).filter(Boolean)
    const backgrounds = tokens.filter(token => token.startsWith('bg-'))
    return {
      rest: tokens.filter(token => !token.startsWith('bg-')).join(' '),
      background: backgrounds.join(' ')
    }
  }

  $: builderClasses = splitBackground(className)
  $: builderTint = builderClasses.background || (variant === 'outline' || variant === 'ghost' ? '' : tintBackgrounds[variant ?? 'default'] ?? '')
</script>

{#if useGlass}
  <Glass
    as={href ? 'a' : 'button'}
    material={variant === 'outline' || variant === 'ghost' ? 'clear' : 'tinted'}
    swell
    pull
    class={glassClass}
    type={href ? undefined : 'button'}
    {...$$restProps}
    on:click
    on:pointerdown
    on:keydown>
    <slot />
  </Glass>
{:else if useGlassBackdrop}
  <ButtonPrimitive.Root
    {builders}
    class={cn(
      'relative isolate inline-flex shrink-0 cursor-pointer items-center justify-center gap-2 whitespace-nowrap rounded-full text-sm font-medium outline-none select-none focus-visible:ring-2 focus-visible:ring-[#3291FF] disabled:pointer-events-none disabled:opacity-50 [&_svg]:shrink-0',
      sizeClasses[size ?? 'default'],
      tintTextClasses[variant ?? 'default'],
      builderClasses.rest
    )}
    type='button'
    {...$$restProps}
    on:click
    on:pointerdown
    on:keydown>
    <GlassBackdrop material={builderTint ? 'tinted' : 'clear'} className={builderTint} />
    <slot />
  </ButtonPrimitive.Root>
{:else}
  <ButtonPrimitive.Root
    {builders}
    class={cn(buttonVariants({ variant, size, className }))}
    type='button'
    {...$$restProps}
    on:click
    on:pointerdown
    on:keydown>
    <slot />
  </ButtonPrimitive.Root>
{/if}
