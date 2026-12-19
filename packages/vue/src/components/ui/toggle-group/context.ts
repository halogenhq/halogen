import type { VariantProps } from 'class-variance-authority';
import type { InjectionKey } from 'vue';
import type { toggleVariants } from '@/components/ui/toggle.vue';

export type ToggleGroupContext = VariantProps<typeof toggleVariants> & {
    spacing?: number;
    orientation?: 'horizontal' | 'vertical';
};

export const toggleGroupKey: InjectionKey<ToggleGroupContext> = Symbol('toggle-group');
