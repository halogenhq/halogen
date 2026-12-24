import type { Component, EntryStates } from '@halogenhq/core';
import type { PerSize } from '@halogenhq/core/grid';

// What the `schema` slot draws. `states` holds the components' values and URLs, and a grid that `fits` its content
// sizes a table's cell.
export type EntrySchema = {
    components: Component[];
    columns: PerSize<number>;
    states: EntryStates;
    fits?: boolean;
};
