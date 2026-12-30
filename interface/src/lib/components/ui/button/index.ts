import { type VariantProps, tv } from 'tailwind-variants'

import Root from './button.svelte'

import type { Button as ButtonPrimitive } from 'bits-ui'

const buttonVariants = tv({
  base: 'press-feedback relative inline-flex items-center justify-center gap-2 whitespace-nowrap rounded-xl border text-sm font-medium focus-visible:outline-hidden focus-visible:ring-2 focus-visible:ring-ring/60 focus-visible:ring-offset-2 focus-visible:ring-offset-background disabled:pointer-events-none disabled:opacity-50',
  variants: {
    variant: {
      default: 'border-transparent bg-primary text-primary-foreground shadow-sm hover:brightness-105',
      destructive: 'border-transparent bg-destructive text-destructive-foreground shadow-sm hover:brightness-105',
      outline: 'border-border bg-transparent text-foreground hover:bg-accent/60',
      secondary: 'border-border bg-secondary text-secondary-foreground hover:bg-secondary/80',
      ghost: 'border-transparent text-foreground hover:bg-foreground/10',
      link: 'border-transparent text-primary underline-offset-4 hover:underline active:opacity-70'
    },
    size: {
      default: 'h-10 px-4 py-2',
      sm: 'h-9 rounded-lg px-3 text-xs',
      xs: 'h-8 rounded-lg px-2.5 text-xs',
      lg: 'h-12 rounded-xl px-8',
      icon: 'size-10',
      'icon-sm': 'size-8 rounded-lg text-xs',
      'icon-lg': '!size-12 rounded-xl px-8'
    }
  },
  defaultVariants: {
    variant: 'default',
    size: 'default'
  }
})

const iconSizes = {
  xs: '0.6rem',
  sm: '0.7rem',
  default: '0.8rem',
  lg: '1.2rem',
  icon: '1rem',
  'icon-sm': '0.7rem',
  'icon-lg': '1rem'
}

type Variant = VariantProps<typeof buttonVariants>['variant']
type Size = VariantProps<typeof buttonVariants>['size']

type Props = ButtonPrimitive.Props & {
  variant?: Variant
  size?: Size
  class?: string
}

type Events = ButtonPrimitive.Events

export {
  Root,
  type Props,
  type Events,
  Root as Button,
  type Props as ButtonProps,
  type Events as ButtonEvents,
  buttonVariants,
  iconSizes
}
