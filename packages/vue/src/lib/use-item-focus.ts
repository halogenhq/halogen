import { toValue, watch, type MaybeRefOrGetter } from 'vue';

const FIELDS = 'input, select, textarea, [role=combobox], [role=radio], [role=switch], [contenteditable=true]';

// The focus of a list whose items come and go: an added item's first field, and after a delete the next item, then the
// one before, then the list's Add. Each item is marked `data-item`, and Add `data-item-add`.
export function useItemFocus(root: MaybeRefOrGetter<HTMLElement | null>, keys: MaybeRefOrGetter<string[]>) {
    let pending: { key?: string; fields: boolean } | undefined;

    watch(
        () => [...toValue(keys)],
        (shown) => {
            const list = toValue(root);
            const next = pending;
            if (!list || !next) return;
            pending = undefined;
            // The keys differ between the server and the browser, so an item is found by its place. A nested list has
            // items of its own.
            const items = [...list.querySelectorAll('[data-item]')].filter(
                (item) => !list.contains(item.parentElement!.closest('[data-item]')),
            );
            const item = next.key === undefined ? undefined : items[shown.indexOf(next.key)];
            const places = [
                ...(item && next.fields ? item.querySelectorAll<HTMLElement>(FIELDS) : []),
                ...(item ? item.querySelectorAll<HTMLElement>(`button, ${FIELDS}`) : []),
                ...list.querySelectorAll<HTMLElement>(':scope > [data-item-add]'),
                list,
            ];
            for (const place of places) {
                if (place !== list && place.tabIndex < 0) continue;
                place.focus();
                if (document.activeElement === place) return;
            }
        },
        { flush: 'post' },
    );

    return {
        focusAdded: (key: string) => void (pending = { key, fields: true }),
        focusAfter: (index: number) => {
            const shown = toValue(keys);
            pending = { key: shown[index + 1] ?? shown[index - 1], fields: false };
        },
    };
}
