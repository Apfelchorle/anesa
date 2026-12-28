import { type VariantProps, tv } from 'tailwind-variants'

import Root from './toggle.svelte'

export const toggleVariants = tv({
  base: 'relative inline-flex items-center justify-center rounded-xl text-sm font-medium transition-[background-color,border-color,color,box-shadow,filter,translate,scale] duration-200 ease-out hover:bg-foreground/8 hover:text-foreground focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring/60 focus-visible:ring-offset-2 focus-visible:ring-offset-background motion-safe:active:scale-[0.97] disabled:pointer-events-none disabled:opacity-50 disabled:active:scale-100',
  variants: {
    variant: {
      default: 'glass-button-primary',
      destructive: 'glass-button-destructive',
      outline: 'glass-button-outline data-[state=on]:bg-foreground/12 data-[state=on]:text-foreground',
      secondary: 'glass-button-secondary',
      ghost: 'glass-button-ghost data-[state=on]:border-foreground/10 data-[state=on]:bg-foreground/12 data-[state=on]:text-foreground data-[state=on]:shadow-[inset_0_1px_0_0_color-mix(in_srgb,white_12%,transparent)]',
      link: 'text-primary underline-offset-4 hover:underline active:opacity-70'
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

export {
  Root,
  //
  Root as Toggle
}
