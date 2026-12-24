import { isVisiting, isWriting, subscribeToVisits } from '@halogenhq/core';
import type { VisitOptions } from '@inertiajs/core';
import { toast } from '@/lib/toast';
import { useSnapshot, type Current } from '@/lib/use-snapshot.svelte';

export function useIsWriting(): Current<boolean> {
    return useSnapshot({ subscribe: subscribeToVisits, getSnapshot: isWriting }, (writing) => writing);
}

export function useIsVisiting(): Current<boolean> {
    return useSnapshot({ subscribe: subscribeToVisits, getSnapshot: isVisiting }, (visiting) => visiting);
}

// The `onError` of a write outside any form, whose errors nothing else on the page shows.
export const toastErrors: VisitOptions['onError'] = (errors) => {
    for (const title of Object.values(errors)) void toast({ status: 'danger', title });
};
