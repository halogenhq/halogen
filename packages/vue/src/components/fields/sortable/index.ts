import { parts } from './parts';

export { default as SortableButtons } from './sortable-buttons.vue';
export { default as SortableHandle } from './sortable-handle.vue';
export { default as SortableInstructions } from './sortable-instructions.vue';
export { default as SortableItem } from './sortable-item.vue';
export { default as SortableList } from './sortable-list.vue';

// Moves its item `by` places on a press. The `render` slot draws it, as a button or a menu's item, by whether it can go
// there.
export const SortableMove = parts.Move;
