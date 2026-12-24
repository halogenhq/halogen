import type { ComponentProps } from 'svelte';
import type { ButtonVariants } from '@/components/ui/button';
import type Button from './button.svelte';

export { buttonVariants } from '@/components/ui/button';
export { default as Button } from './button.svelte';
export { default as PendingLabel } from './pending-label.svelte';

export type ButtonProps = ComponentProps<typeof Button>;
export type ButtonVariant = NonNullable<ButtonVariants['variant']>;
export type ButtonSize = NonNullable<ButtonVariants['size']>;
