import { treeSortable } from '@halogenhq/core/tree-sortable';
import { createParts } from '@ui-sdk/vue/primitive';

export const parts = createParts(treeSortable, { root: 'tbody', item: 'tr', handle: 'button', move: 'button' });
