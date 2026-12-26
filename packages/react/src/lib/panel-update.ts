import { isPanelUpdated, subscribeToPanelUpdate } from '@halogenhq/core';
import { useSyncExternalStore } from 'react';

export function useIsPanelUpdated(): boolean {
    return useSyncExternalStore(subscribeToPanelUpdate, isPanelUpdated, () => false);
}
