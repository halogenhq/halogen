import { isVisiting, isWriting, subscribeToVisits } from '@halogenhq/core';
import type { VisitOptions } from '@inertiajs/core';
import { useSyncExternalStore } from 'react';
import { toast } from '@/lib/toast';

export function useIsWriting(): boolean {
    return useSyncExternalStore(subscribeToVisits, isWriting, () => false);
}

export function useIsVisiting(): boolean {
    return useSyncExternalStore(subscribeToVisits, isVisiting, () => false);
}

// The `onError` of a write outside any form, whose errors nothing else on the page shows.
export const toastErrors: VisitOptions['onError'] = (errors) => {
    for (const title of Object.values(errors)) void toast({ status: 'danger', title });
};
