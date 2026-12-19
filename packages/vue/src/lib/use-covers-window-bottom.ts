import { coverWindowBottom } from '@halogenhq/core';
import { toValue, watchPostEffect, type MaybeRefOrGetter } from 'vue';

// While `covers`, the layer that calls it lies over the window's bottom on a phone, where toasts then leave room for it.
export function useCoversWindowBottom(covers: MaybeRefOrGetter<boolean>) {
    watchPostEffect((onCleanup) => {
        if (toValue(covers)) onCleanup(coverWindowBottom());
    });
}
