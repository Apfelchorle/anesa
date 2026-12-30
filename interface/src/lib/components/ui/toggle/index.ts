import { type VariantProps, tv } from 'tailwind-variants'

import Root from './toggle.svelte'

import { cn } from '#lib/utils'

export const toggleVariants = tv({
  base: 'relative inline-flex items-center justify-center rounded-xl border text-sm font-medium transition-[background-color,border-color,color,box-shadow,filter,translate,scale] duration-200 ease-out hover:bg-foreground/8 hover:text-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring/60 focus-visible:ring-offset-2 focus-visible:ring-offset-background motion-safe:active:scale-[0.97] disabled:pointer-events-none disabled:opacity-50 disabled:active:scale-100',
  variants: {
    variant: {
      default: 'border-transparent bg-primary text-primary-foreground',
      destructive: 'border-transparent bg-destructive text-destructive-foreground',
      outline: 'border-border bg-transparent data-[state=on]:bg-foreground/12 data-[state=on]:text-foreground',
      secondary: 'border-border bg-secondary text-secondary-foreground',
      ghost: 'border-transparent data-[state=on]:border-foreground/10 data-[state=on]:bg-foreground/12 data-[state=on]:text-foreground',
      link: 'border-transparent text-primary underline-offset-4 hover:underline active:opacity-70'
    },
    size: {
      default: 'h-10 px-4 py-2',
      sm: 'h-9 rounded-lg px-3 text-xs',
      xs: 'h-8 rounded-lg px-2.5 text-xs',
      lg: 'h-12 rounded-xl px-8',
      icon: 'size-10',
      'icon-sm': 'size-8 rounded-lg text-xs'
    }
  },
  defaultVariants: {
    variant: 'default',
    size: 'default'
  }
})

export type Variant = VariantProps<typeof toggleVariants>['variant']
export type Size = VariantProps<typeof toggleVariants>['size']

const tintBackgrounds: Record<string, string> = {
  default: 'bg-primary',
  destructive: 'bg-destructive',
  outline: '',
  secondary: 'bg-secondary',
  ghost: '',
  link: ''
}

/** Splits a toggle's background onto the real glass layer in modern UI. */
export function toggleSurface (variant: Variant | undefined, size: Size | undefined, className: string | null | undefined, modern: boolean) {
  const base = toggleVariants({ variant, size })
  if (!modern) return { rootClass: cn(base, className), backdropClass: '', material: 'clear' as const }

  const baseTokens = base.split(/\s+/).filter(Boolean)
  const baseBackgrounds = baseTokens.filter(token => token.startsWith('bg-'))
  const baseRest = baseTokens.filter(token => !token.startsWith('bg-')).join(' ')
  const extraTokens = (className ?? '').split(/\s+/).filter(Boolean)
  const extraBackgrounds = extraTokens.filter(token => token.startsWith('bg-'))
  const extraRest = extraTokens.filter(token => !token.startsWith('bg-')).join(' ')
  const backdropClass = extraBackgrounds.join(' ') || baseBackgrounds.join(' ') || tintBackgrounds[variant ?? 'default'] || ''
  return {
    rootClass: cn(baseRest, 'relative isolate', extraRest),
    backdropClass,
    material: backdropClass ? 'tinted' as const : 'clear' as const
  }
}

export {
  Root,
  //
  Root as Toggle
}
