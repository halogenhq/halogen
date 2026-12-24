import { createSelection, type Selection, type SelectionOptions } from '@halogenhq/core/table';
import { useSession } from '@/lib/use-session.svelte';

// One object for the list's life, which renders nothing again as the selection changes: what shows it follows it with
// `useSnapshot`, so that a checkbox leaves the list as it is.
export function useSelection(options: () => SelectionOptions): Selection {
    return useSession(createSelection, options);
}

// What Escape already belongs to: a field, an open popup's trigger and a dialog.
const OWNS_ESCAPE = 'input, textarea, select, [contenteditable="true"], [aria-expanded="true"], [role="dialog"]';

// Escape clears the selection while the focus is in the list. A menu opened from it is elsewhere in the document.
export function useClearOnEscape(
    list: () => HTMLElement | null | undefined,
    enabled: () => boolean,
    onClear: () => void,
) {
    $effect(() => {
        const element = list();
        if (!element || !enabled()) return;
        const onKeyDown = (event: KeyboardEvent) => {
            if (event.key !== 'Escape' || event.defaultPrevented) return;
            if (event.target instanceof Element && event.target.closest(OWNS_ESCAPE)) return;
            onClear();
        };
        element.addEventListener('keydown', onKeyDown);
        return () => element.removeEventListener('keydown', onKeyDown);
    });
}
