import { createSelection, type Selection, type SelectionOptions } from '@halogenhq/core/table';
import { useLayoutEffect, useState } from 'react';

// One object for the list's life, which draws nothing again as the selection changes: what shows it follows it with
// `useSnapshot`, so that a checkbox leaves the list as it is.
export function useSelection(options: SelectionOptions): Selection {
    const [selection] = useState(() => createSelection(options));
    useLayoutEffect(() => selection.setOptions(options));
    return selection;
}
