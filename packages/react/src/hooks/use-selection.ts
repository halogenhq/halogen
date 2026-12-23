import { createSelection, type Selection, type SelectionOptions } from '@halogenhq/core/table';
import { useEffect, useEffectEvent, useLayoutEffect, useState, type RefObject } from 'react';

// One object for the list's life, which draws nothing again as the selection changes: what shows it follows it with
// `useSnapshot`, so that a checkbox leaves the list as it is.
export function useSelection(options: SelectionOptions): Selection {
    const [selection] = useState(() => createSelection(options));
    useLayoutEffect(() => selection.setOptions(options));
    return selection;
}

// What Escape already belongs to: a field, an open popup's trigger and a dialog.
const OWNS_ESCAPE = 'input, textarea, select, [contenteditable="true"], [aria-expanded="true"], [role="dialog"]';

// Escape clears the selection while the focus is in the list. A menu opened from it is elsewhere in the document.
export function useClearOnEscape(list: RefObject<HTMLElement | null>, enabled: boolean, onClear: () => void) {
    const clear = useEffectEvent(onClear);
    useEffect(() => {
        const element = list.current;
        if (!element || !enabled) return;
        const onKeyDown = (event: KeyboardEvent) => {
            if (event.key !== 'Escape' || event.defaultPrevented) return;
            if (event.target instanceof Element && event.target.closest(OWNS_ESCAPE)) return;
            clear();
        };
        element.addEventListener('keydown', onKeyDown);
        return () => element.removeEventListener('keydown', onKeyDown);
    }, [list, enabled]);
}
