import { parts } from './parts';

export { default as SortableButtons } from './sortable-buttons.svelte';
export { default as SortableHandle } from './sortable-handle.svelte';
export { default as SortableInstructions } from './sortable-instructions.svelte';
export { default as SortableItem } from './sortable-item.svelte';
export { default as SortableList } from './sortable-list.svelte';

// Moves its item `by` places on a press. The `render` snippet draws it, as a button or a menu's item, by whether it can
// go there.
export const SortableMove = parts.Move;
