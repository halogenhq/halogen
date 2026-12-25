import { holdUnsavedForm, isLeavingForUpdate, isVisitingConfirmation } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { mayLeave } from '@/lib/leaving';
import { useLocale, usePanel } from '@/lib/panel-context.svelte';

// A visit to another page asks in the panel's dialog, and closing or reloading the tab with the browser's. A
// write, such as the form's own save, a prefetch, and a reload of some of the page's props, such as the sidebar's
// badges, stay on the form. With or without the prompts, a session that ends leaves the page where it is.
export function useUnsavedChanges(isDirty: () => boolean) {
    const panel = usePanel();
    const locale = useLocale();

    $effect(() => {
        if (isDirty()) return holdUnsavedForm();
    });

    $effect(() => {
        if (panel.current.withoutUnsavedChangesAlerts || !isDirty()) return;
        const unload = (event: BeforeUnloadEvent) => {
            if (!isLeavingForUpdate()) event.preventDefault();
        };
        window.addEventListener('beforeunload', unload);
        const stop = router.on('before', ({ detail: { visit } }) => {
            const leaves =
                isVisitingConfirmation() ||
                (visit.method === 'get' && !visit.prefetch && visit.only.length === 0 && visit.except.length === 0);
            if (leaves && !mayLeave(visit, locale.current)) return false;
        });
        return () => {
            window.removeEventListener('beforeunload', unload);
            stop();
        };
    });
}
