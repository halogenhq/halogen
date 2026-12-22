import { useCallback, useLayoutEffect, useRef } from 'react';

const FIELDS = 'input, select, textarea, [role=combobox], [role=radio], [role=switch], [contenteditable=true]';

// The focus of a list whose items come and go: an added item's first field, and after a delete the next item, then the
// one before, then the list's Add. Each item carries its key as `data-item`, and Add is marked `data-item-add`.
export function useItemFocus(keys: string[]) {
    const root = useRef<HTMLDivElement>(null);
    const pending = useRef<{ key?: string; fields: boolean } | null>(null);

    useLayoutEffect(() => {
        const list = root.current;
        const next = pending.current;
        if (!list || !next) return;
        pending.current = null;
        const item = next.key && list.querySelector(`[data-item="${next.key}"]`);
        const places = [
            ...(item && next.fields ? item.querySelectorAll<HTMLElement>(FIELDS) : []),
            ...(item ? item.querySelectorAll<HTMLElement>(`button, ${FIELDS}`) : []),
            ...list.querySelectorAll<HTMLElement>(':scope > [data-item-add]'),
            list,
        ];
        // After the commit, since a tooltip that the focus opens renders its text at once.
        queueMicrotask(() => {
            for (const place of places) {
                if (place !== list && place.tabIndex < 0) continue;
                place.focus();
                if (document.activeElement === place) return;
            }
        });
    });

    return {
        root,
        focusAdded: useCallback((key: string) => void (pending.current = { key, fields: true }), []),
        focusAfter: (index: number) =>
            void (pending.current = { key: keys[index + 1] ?? keys[index - 1], fields: false }),
    };
}
