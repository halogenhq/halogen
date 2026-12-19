import { holdUnsavedForm } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { toValue, watchPostEffect, type MaybeRefOrGetter } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

// A visit to another page asks with the browser's confirmation, and closing or reloading the tab with its prompt. A
// write, such as the form's own save, a prefetch, and a reload of some of the page's props, such as the sidebar's
// badges, stay on the form. With or without the prompts, a session that ends leaves the page where it is.
export function useUnsavedChanges(isDirty: MaybeRefOrGetter<boolean>) {
    const panel = usePanel();
    const t = useTranslator();

    watchPostEffect((onCleanup) => {
        if (toValue(isDirty)) onCleanup(holdUnsavedForm());
    });

    watchPostEffect((onCleanup) => {
        if (!(panel.value.unsavedChangesAlerts ?? false) || !toValue(isDirty)) return;
        const message = t('resources.form.unsaved_changes');
        const unload = (event: BeforeUnloadEvent) => event.preventDefault();
        window.addEventListener('beforeunload', unload);
        const stop = router.on('before', ({ detail: { visit } }) => {
            const leaves =
                visit.method === 'get' && !visit.prefetch && visit.only.length === 0 && visit.except.length === 0;
            if (leaves && !window.confirm(message)) return false;
        });
        onCleanup(() => {
            window.removeEventListener('beforeunload', unload);
            stop();
        });
    });
}
