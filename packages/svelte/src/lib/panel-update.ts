import { isPanelUpdated, subscribeToPanelUpdate } from '@halogenhq/core';
import { useSnapshot, type Current } from '@/lib/use-snapshot.svelte';

export function useIsPanelUpdated(): Current<boolean> {
    return useSnapshot({ subscribe: subscribeToPanelUpdate, getSnapshot: isPanelUpdated }, (updated) => updated);
}
