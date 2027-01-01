import type { FormStore } from '@halogenhq/core';
import { itemFocus } from '@halogenhq/core/list-fields';
import { toValue, watch, type MaybeRefOrGetter } from 'vue';

// `keys` are those of the items as the list draws them.
export function useItemFocus(root: MaybeRefOrGetter<HTMLElement | null>, keys: MaybeRefOrGetter<string[]>) {
    const focus = itemFocus();
    watch(
        () => [...toValue(keys)],
        (shown) => focus.settle(toValue(root), shown),
        { flush: 'post' },
    );
    return {
        focusAdded: focus.added,
        focusAfter: (index: number) => focus.removed(toValue(keys), index),
        follow: (store: FormStore, keysOf: () => string[]) => focus.follow(() => toValue(root), store, keysOf),
    };
}
