import { getContext, setContext } from 'svelte';
import type { ToggleVariants } from '@/components/ui/toggle';

export type ToggleGroupContext = ToggleVariants & { spacing?: number; orientation?: 'horizontal' | 'vertical' };

const key = Symbol('toggle-group');

export const setToggleGroup = (context: ToggleGroupContext) => setContext(key, context);

export const useToggleGroup = () =>
    getContext<ToggleGroupContext | undefined>(key) ?? {
        size: 'default',
        variant: 'default',
        spacing: 2,
        orientation: 'horizontal',
    };
