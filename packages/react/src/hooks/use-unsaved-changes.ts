import { holdUnsavedForm, isLeavingForUpdate, isVisitingConfirmation } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { useEffect } from 'react';
import { mayLeave } from '@/lib/leaving';
import { useLocale, usePanel } from '@/lib/panel-context';

// A visit to another page asks in the panel's dialog, and closing or reloading the tab with the browser's. A
// write, such as the form's own save, a prefetch, and a reload of some of the page's props, such as the sidebar's
// badges, stay on the form. With or without the prompts, a session that ends leaves the page where it is.
export function useUnsavedChanges(isDirty: boolean) {
    const alerts = !usePanel().withoutUnsavedChangesAlerts;
    const locale = useLocale();

    useEffect(() => (isDirty ? holdUnsavedForm() : undefined), [isDirty]);

    useEffect(() => {
        if (!alerts || !isDirty) return;
        // Its code comes ahead of the question, which may be about a page that the network no longer loads.
        void import('@/components/actions/discard-dialog');
        const unload = (event: BeforeUnloadEvent) => {
            if (!isLeavingForUpdate()) event.preventDefault();
        };
        window.addEventListener('beforeunload', unload);
        const stop = router.on('before', ({ detail: { visit } }) => {
            const leaves =
                isVisitingConfirmation() ||
                (visit.method === 'get' && !visit.prefetch && visit.only.length === 0 && visit.except.length === 0);
            if (leaves && !mayLeave(visit, locale)) return false;
        });

        return () => {
            window.removeEventListener('beforeunload', unload);
            stop();
        };
    }, [alerts, isDirty, locale]);
}
