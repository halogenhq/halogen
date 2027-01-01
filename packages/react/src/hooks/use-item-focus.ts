import type { FormStore } from '@halogenhq/core';
import { itemFocus } from '@halogenhq/core/list-fields';
import { useCallback, useLayoutEffect, useRef, useState } from 'react';

// `keys` are those of the items as the list draws them.
export function useItemFocus(keys: string[]) {
    const root = useRef<HTMLDivElement>(null);
    const [focus] = useState(itemFocus);
    useLayoutEffect(() => focus.settle(root.current, keys));
    return {
        root,
        focusAdded: focus.added,
        focusAfter: (index: number) => focus.removed(keys, index),
        follow: useCallback(
            (store: FormStore, keysOf: () => string[]) => focus.follow(() => root.current, store, keysOf),
            [focus],
        ),
    };
}
