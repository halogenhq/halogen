import type { FormStore } from '@halogenhq/core';
import { itemFocus } from '@halogenhq/core/list-fields';
import { untrack } from 'svelte';

// `keys` are those of the items as the list draws them.
export function useItemFocus(root: () => HTMLElement | null | undefined, keys: () => string[]) {
    const focus = itemFocus();
    $effect(() => {
        const shown = [...keys()];
        untrack(() => focus.settle(root(), shown));
    });
    return {
        focusAdded: focus.added,
        focusAfter: (index: number) => focus.removed(keys(), index),
        follow: (store: FormStore, keysOf: () => string[]) => focus.follow(root, store, keysOf),
    };
}
