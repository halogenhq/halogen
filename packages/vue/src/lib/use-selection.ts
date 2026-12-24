import { createSelection, type Selection, type SelectionOptions } from '@halogenhq/core/table';
import { toValue, watchEffect, watchPostEffect, type MaybeRefOrGetter } from 'vue';

// One object for the list's life, which renders nothing again as the selection changes: what shows it follows it with
// `useSnapshot`, so that a checkbox leaves the list as it is.
export function useSelection(options: () => SelectionOptions): Selection {
    const selection = createSelection(options());
    watchEffect(() => selection.setOptions(options()));
    return selection;
}

// What Escape already belongs to: a field, an open popup's trigger and a dialog.
const OWNS_ESCAPE = 'input, textarea, select, [contenteditable="true"], [aria-expanded="true"], [role="dialog"]';

// Escape clears the selection while the focus is in the list. A menu opened from it is elsewhere in the document.
export function useClearOnEscape(
    list: MaybeRefOrGetter<HTMLElement | null>,
    enabled: MaybeRefOrGetter<boolean>,
    onClear: () => void,
) {
    watchPostEffect((onCleanup) => {
        const element = toValue(list);
        if (!element || !toValue(enabled)) return;
        const onKeyDown = (event: KeyboardEvent) => {
            if (event.key !== 'Escape' || event.defaultPrevented) return;
            if (event.target instanceof Element && event.target.closest(OWNS_ESCAPE)) return;
            onClear();
        };
        element.addEventListener('keydown', onKeyDown);
        onCleanup(() => element.removeEventListener('keydown', onKeyDown));
    });
}
