import { coverWindowBottom } from '@halogenhq/core';
import { useEffect } from 'react';

// While `covers`, the layer that calls it lies over the window's bottom on a phone, where toasts then leave room for it.
export function useCoversWindowBottom(covers: boolean) {
    useEffect(() => (covers ? coverWindowBottom() : undefined), [covers]);
}
