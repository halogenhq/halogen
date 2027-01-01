import type { Component, EntryStates } from '@halogenhq/core';
import type { PerSize } from '@halogenhq/core/grid';

// What the `schema` slot draws. `states` holds the values and URLs of the components in the item at `index`, and a grid
// that `fits` its content sizes a table's cell.
export type EntrySchema = {
    components: Component[];
    columns: PerSize<number>;
    states: EntryStates;
    index: number;
    fits?: boolean;
};
