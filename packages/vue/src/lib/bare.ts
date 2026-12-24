import type { FunctionalComponent } from 'vue';

// Its slot alone, in place of a wrapper that only some of what a component draws takes.
export const Bare: FunctionalComponent = (_, { slots }) => slots.default?.();
