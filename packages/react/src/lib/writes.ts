import { isVisiting, isWriting, refusedWriteToasts, subscribeToVisits, type Translator } from '@halogenhq/core';
import type { VisitOptions } from '@inertiajs/core';
import { useSyncExternalStore } from 'react';
import { toast } from '@/lib/toast';

export function useIsWriting(): boolean {
    return useSyncExternalStore(subscribeToVisits, isWriting, () => false);
}

export function useIsVisiting(): boolean {
    return useSyncExternalStore(subscribeToVisits, isVisiting, () => false);
}

// The `onHttpException` of a write that the page shows before the server answers: its refusal shows as a toast rather
// than as the error page. Core's `followSession` answers an ended session.
export function keepPageOnRefusal(t: Translator): VisitOptions['onHttpException'] {
    return (response) => {
        if (response.status === 401) return;
        refusedWriteToasts(response, t).forEach((notification) => void toast(notification));
        return false;
    };
}

// The `onError` of a write outside any form, whose errors nothing else on the page shows.
export const toastErrors: VisitOptions['onError'] = (errors) => {
    for (const title of Object.values(errors)) void toast({ status: 'danger', title });
};
