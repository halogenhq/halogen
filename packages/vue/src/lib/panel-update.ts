import { isPanelUpdated, subscribeToPanelUpdate } from '@halogenhq/core';
import type { Ref } from 'vue';
import { useSnapshot } from '@/lib/use-snapshot';

export function useIsPanelUpdated(): Readonly<Ref<boolean>> {
    return useSnapshot({ subscribe: subscribeToPanelUpdate, getSnapshot: isPanelUpdated }, (updated) => updated);
}
