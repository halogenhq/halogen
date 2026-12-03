import { router, usePage } from '@inertiajs/react';
import { useEffect } from 'react';
import { useTranslator } from '@/lib/i18n';

/**
 * Asks before leaving a form with unsaved changes, when the panel turns `unsavedChangesAlerts` on: a visit to another
 * page asks with the browser's confirmation, and closing or reloading the tab with its prompt. A write, such as the
 * form's own save, a prefetch, and a reload of some of the page's props, such as the sidebar's badges, stay on the form.
 */
export function useUnsavedChanges(isDirty: boolean) {
    const alerts = usePage().props.panel.unsavedChangesAlerts ?? false;
    const t = useTranslator();
    const message = t('resources.form.unsaved_changes');

    useEffect(() => {
        if (!alerts || !isDirty) return;
        const unload = (event: BeforeUnloadEvent) => event.preventDefault();
        window.addEventListener('beforeunload', unload);
        const stop = router.on('before', ({ detail: { visit } }) => {
            const leaves =
                visit.method === 'get' && !visit.prefetch && visit.only.length === 0 && visit.except.length === 0;
            if (leaves && !window.confirm(message)) return false;
        });

        return () => {
            window.removeEventListener('beforeunload', unload);
            stop();
        };
    }, [alerts, isDirty, message]);
}
