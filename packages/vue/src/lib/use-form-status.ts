import type { FormStore } from '@halogenhq/core';
import { watchPostEffect } from 'vue';
import { useFormSelector } from '@/lib/use-form-store';

// What the form's status shows. A save that the network drops may go again once the browser is back online.
export function useFormStatus(store: FormStore) {
    const failure = useFormSelector(store, (form) => form.failure);
    const status = {
        saving: useFormSelector(store, (form) => form.processing),
        failure,
        // As the tabs count them, a list with its items is one field.
        errors: useFormSelector(
            store,
            (form) => new Set(Object.keys(form.errors).map((name) => name.split('.')[0])).size,
        ),
        isDirty: useFormSelector(store, (form) => form.isDirty),
        saved: useFormSelector(store, (form) => form.autosave === 'saved'),
    };

    const dropped = useFormSelector(store, (form) => form.failure === 'offline' || form.failure === 'unreachable');
    watchPostEffect((onCleanup) => {
        if (!dropped.value) return;
        const again = () => store.resume();
        window.addEventListener('online', again, { once: true });
        onCleanup(() => window.removeEventListener('online', again));
    });

    return status;
}
