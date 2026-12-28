import { sortable } from '@halogenhq/core/sortable';
import { createParts } from '@ui-sdk/svelte/primitive';
import type { Snippet } from 'svelte';

export const parts = createParts(sortable, { root: 'div', item: 'div', handle: 'button', move: 'button' });

// Draws a list or an item as another element.
export type DrawnItem = Snippet<[{ props: Record<string, unknown>; children?: Snippet<[any]>; state?: object }]>;
