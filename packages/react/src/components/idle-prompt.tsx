import { shownPanel } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useSyncExternalStore } from 'react';
import { Suspense } from '@/components/suspense';
import { lazyExport } from '@/lib/lazy';

const IdleDialog = lazyExport(() => import('@/components/idle-dialog'), 'IdleDialog');

const reports = () => shownPanel()?.reportsActivity === true;
const subscribe = (listener: () => void) => router.on('navigate', listener);

// Beside the page, whose layout may be a host's own. The server ends an idle login without it too.
export function IdlePrompt() {
    return useSyncExternalStore(subscribe, reports, () => false) ? (
        <Suspense failed={null}>
            <IdleDialog />
        </Suspense>
    ) : null;
}
