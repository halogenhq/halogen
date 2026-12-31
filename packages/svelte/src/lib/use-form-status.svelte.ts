import type { FormStore } from '@halogenhq/core';
import { useFormSelector } from '@/lib/use-form-store.svelte';

// What the form's status shows. A save that the network drops may go again once the browser is back online.
export function useFormStatus(store: FormStore) {
    const status = {
        saving: useFormSelector(store, (form) => form.processing),
        failure: useFormSelector(store, (form) => form.failure),
        // As the tabs count them, a list with its items is one field.
        errors: useFormSelector(
            store,
            (form) => new Set(Object.keys(form.errors).map((name) => name.split('.')[0])).size,
        ),
        isDirty: useFormSelector(store, (form) => form.isDirty),
        saved: useFormSelector(store, (form) => form.autosave === 'saved'),
    };

    const dropped = useFormSelector(store, (form) => form.failure === 'offline' || form.failure === 'unreachable');
    $effect(() => {
        if (!dropped.current) return;
        const again = () => store.resume();
        window.addEventListener('online', again, { once: true });
        return () => window.removeEventListener('online', again);
    });

    return status;
}
