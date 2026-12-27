import { treeSortable } from '@halogenhq/core/tree-sortable';
import { createParts } from '@ui-sdk/svelte/primitive';
import { getContext, setContext } from 'svelte';
import type { RowState } from '@/components/table/data-table-cells';

export const parts = createParts(treeSortable, { root: 'tbody', item: 'tr', handle: 'button', move: 'button' });

type Nesting = {
    // Whether the user may move the row to another parent.
    allows: (row: RowState) => boolean;
    titleOf: (key: string) => string;
};
const NESTING = Symbol('halogen-nesting');

// What a row's menu asks of the tree.
export const provideNesting = (nesting: Nesting) => setContext(NESTING, nesting);
export const useNesting = () => getContext<Nesting>(NESTING);
