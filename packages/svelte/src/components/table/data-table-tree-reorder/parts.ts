import { treeSortable } from '@halogenhq/core/tree-sortable';
import { createParts } from '@ui-sdk/svelte/primitive';

export const parts = createParts(treeSortable, { root: 'tbody', item: 'tr', handle: 'button' });
