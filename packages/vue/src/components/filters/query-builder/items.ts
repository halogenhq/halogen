import type { QueryBuilderProps } from '@halogenhq/core';
import type { Group } from '@halogenhq/core/query-builder';
import { nextTick } from 'vue';

export type Context = {
    builder: QueryBuilderProps;
    // `maxRules` counts the rules of the whole tree.
    root: Group;
};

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
