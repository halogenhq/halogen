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
