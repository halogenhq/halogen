import { getLeaving, keepEditing, leave, subscribeToLeaving } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useEffect, useSyncExternalStore } from 'react';
import { Suspense } from '@/components/suspense';
import { lazyExport } from '@/lib/lazy';
import { LocaleContext } from '@/lib/panel-context';

const DiscardDialog = lazyExport(() => import('@/components/actions/discard-dialog'), 'DiscardDialog');

// Asks before a visit leaves a changed form (`useUnsavedChanges`). It sits beside the page, whose layout may be a
// host's own.
export function LeavePrompt() {
    const leaving = useSyncExternalStore(subscribeToLeaving, getLeaving, () => undefined);
    useEffect(() => router.on('navigate', keepEditing), []);
    if (!leaving) return null;
    return (
        <LocaleContext value={leaving.locale ?? null}>
            <Suspense>
                <DiscardDialog open={leaving.open} onKeep={keepEditing} onDiscard={leave} />
            </Suspense>
        </LocaleContext>
    );
}
