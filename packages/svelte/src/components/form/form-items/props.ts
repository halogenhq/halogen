import type { FormContext } from '@/components/form/form-field';

// What `items.svelte` gives each of its items, with the class and the style of its place.
export type ItemProps<C> = { component: C; context: FormContext; class?: string; style?: string };
