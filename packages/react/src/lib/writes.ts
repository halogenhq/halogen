import { isRequesting, isWriting, subscribeToRequests } from '@halogenhq/core';
import { useSyncExternalStore } from 'react';

export function useIsWriting(): boolean {
    return useSyncExternalStore(subscribeToRequests, isWriting);
}

export function useIsRequesting(): boolean {
    return useSyncExternalStore(subscribeToRequests, isRequesting);
}
