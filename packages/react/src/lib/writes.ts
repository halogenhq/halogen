import { isWriting, subscribeToWrites } from '@halogenhq/core';
import { useSyncExternalStore } from 'react';

/** Whether a visit that writes is in flight, re-rendering when that changes. */
export function useIsWriting(): boolean {
    return useSyncExternalStore(subscribeToWrites, isWriting);
}
