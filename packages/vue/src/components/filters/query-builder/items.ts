import type { QueryBuilderProps } from '@halogenhq/core';
import type { Group } from '@halogenhq/core/query-builder';
import { nextTick } from 'vue';

export type Context = {
    builder: QueryBuilderProps;
    // `maxRules` counts the rules of the whole tree.
    root: Group;
};

// An edit carries the key from the item that it replaces, so that a control keeps its place and its focus as the items
// before it come and go.
const keys = new WeakMap<object, string>();
let lastKey = 0;

export function keyOf(item: object): string {
    let key = keys.get(item);
    if (key === undefined) {
        key = String((lastKey += 1));
        keys.set(item, key);
    }
    return key;
}

// Takes over the key of `previous`.
export function replacing<T extends object>(previous: object, next: T): T {
    keys.set(next, keyOf(previous));
    return next;
}

// Moves the focus to the field of the item at `index`, or to `fallback` past the last one, once the change shows.
export async function changeAndFocus(
    change: () => void,
    list: () => HTMLElement | null,
    index: number,
    fallback?: () => HTMLElement | null,
) {
    change();
    await nextTick();
    const items = list()?.querySelectorAll(':scope > [data-query-item]') ?? [];
    const field = items[index]?.querySelector<HTMLElement>('[role=combobox]');
    (field ?? fallback?.())?.focus();
}
