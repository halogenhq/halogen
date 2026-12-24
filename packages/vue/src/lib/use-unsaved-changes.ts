import { holdUnsavedForm, isVisitingConfirmation } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { toValue, watchPostEffect, type MaybeRefOrGetter } from 'vue';
import { mayLeave } from '@/lib/leaving';
import { useLocale, usePanel } from '@/lib/panel-context';

// A visit to another page asks in the panel's dialog, and closing or reloading the tab with the browser's. A
// write, such as the form's own save, a prefetch, and a reload of some of the page's props, such as the sidebar's
// badges, stay on the form. With or without the prompts, a session that ends leaves the page where it is.
export function useUnsavedChanges(isDirty: MaybeRefOrGetter<boolean>) {
    const panel = usePanel();
    const locale = useLocale();

    watchPostEffect((onCleanup) => {
        if (toValue(isDirty)) onCleanup(holdUnsavedForm());
    });

    watchPostEffect((onCleanup) => {
        if (panel.value.withoutUnsavedChangesAlerts || !toValue(isDirty)) return;
        const unload = (event: BeforeUnloadEvent) => event.preventDefault();
        window.addEventListener('beforeunload', unload);
        const stop = router.on('before', ({ detail: { visit } }) => {
            const leaves =
                isVisitingConfirmation() ||
                (visit.method === 'get' && !visit.prefetch && visit.only.length === 0 && visit.except.length === 0);
            if (leaves && !mayLeave(visit, locale.value)) return false;
        });
        onCleanup(() => {
            window.removeEventListener('beforeunload', unload);
            stop();
        });
    });
}
