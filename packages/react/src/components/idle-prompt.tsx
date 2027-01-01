import { shownPanel } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useSyncExternalStore } from 'react';
import { Suspense } from '@/components/suspense';
import { lazyExport } from '@/lib/lazy';

const IdleDialog = lazyExport(() => import('@/components/idle-dialog'), 'IdleDialog');

const isFollowed = () => Boolean(shownPanel()?.reportsActivity || shownPanel()?.loginSecondsLeft);
const subscribe = (listener: () => void) => router.on('navigate', listener);

// Beside the page, whose layout may be a host's own. The server ends the login without it too.
export function IdlePrompt() {
    return useSyncExternalStore(subscribe, isFollowed, () => false) ? (
        <Suspense failed={null}>
            <IdleDialog />
        </Suspense>
    ) : null;
}
