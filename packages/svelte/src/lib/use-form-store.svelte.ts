import type { FieldSnapshot, FormSnapshot, FormStore, HostForm, HostFormSnapshot } from '@halogenhq/core';
import { createFormSession, type FormSessionOptions } from '@halogenhq/core/form-session';
import { untrack } from 'svelte';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { useSession } from '@/lib/use-session.svelte';
import { useSnapshot, type Current } from '@/lib/use-snapshot.svelte';

export type UseFormStoreOptions = Omit<FormSessionOptions, 't' | 'notify'>;

// The store is one object for the component's life, which renders nothing again as the form changes:
// `useFormSelector` follows what a component shows of it.
export function useFormStore(options: () => UseFormStoreOptions): FormStore {
    const t = useTranslator();
    const session = useSession(createFormSession, () => ({ ...options(), t, notify: toast }));
    // A session that nothing follows sends no change and keeps no draft.
    $effect(() => untrack(() => session.subscribe(() => {})));
    return session;
}

export function useFormSelector<Selected>(
    form: HostForm,
    select: (form: HostFormSnapshot) => Selected,
): Current<Selected>;
export function useFormSelector<Selected>(
    store: FormStore,
    select: (form: FormSnapshot) => Selected,
): Current<Selected>;
export function useFormSelector<Selected>(
    store: FormStore | HostForm,
    select: (form: FormSnapshot) => Selected,
): Current<Selected> {
    return useSnapshot(store as FormStore, select);
}

export function useFormField(store: FormStore, name: () => string): Current<FieldSnapshot> {
    return useSnapshot(store, () => store.getField(name()));
}
