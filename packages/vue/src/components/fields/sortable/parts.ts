import { sortable } from '@halogenhq/core/sortable';
import { createParts } from '@ui-sdk/vue/primitive';

export const parts = createParts(sortable, { root: 'div', item: 'div', handle: 'button', move: 'button' });
