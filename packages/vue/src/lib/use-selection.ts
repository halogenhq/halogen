import { createSelection, type Selection, type SelectionOptions } from '@halogenhq/core/table';
import { watchEffect } from 'vue';

// One object for the list's life, which renders nothing again as the selection changes: what shows it follows it with
// `useSnapshot`, so that a checkbox leaves the list as it is.
export function useSelection(options: () => SelectionOptions): Selection {
    const selection = createSelection(options());
    watchEffect(() => selection.setOptions(options()));
    return selection;
}
