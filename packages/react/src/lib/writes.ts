import { isRequesting, isWriting, subscribeToRequests } from '@halogenhq/core';
import { useSyncExternalStore } from 'react';

/** Whether a visit that writes is in flight, re-rendering when that changes. */
export function useIsWriting(): boolean {
    return useSyncExternalStore(subscribeToRequests, isWriting);
}

/** Whether any request through Inertia is in flight, re-rendering when that changes. */
export function useIsRequesting(): boolean {
    return useSyncExternalStore(subscribeToRequests, isRequesting);
}
