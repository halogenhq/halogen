import { isVisiting, isWriting, subscribeToVisits } from '@halogenhq/core';
import { useSyncExternalStore } from 'react';

export function useIsWriting(): boolean {
    return useSyncExternalStore(subscribeToVisits, isWriting);
}

export function useIsVisiting(): boolean {
    return useSyncExternalStore(subscribeToVisits, isVisiting);
}
