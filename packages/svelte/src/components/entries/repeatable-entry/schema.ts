import type { Component, EntryStates } from '@halogenhq/core';
import type { PerSize } from '@halogenhq/core/grid';
import type { Snippet } from 'svelte';

// Draws a repeatable entry's children. `states` holds their values and URLs, and a grid that `fits` its content sizes a
// table's cell.
export type EntrySchema = Snippet<
    [components: Component[], columns: PerSize<number>, states: EntryStates, fits?: boolean]
>;
