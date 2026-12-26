import {
    storeAt,
    type FieldSnapshot,
    type FormSnapshot,
    type FormStore,
    type HostForm,
    type HostFormSnapshot,
} from '@halogenhq/core';
import { createFormSession, type FormSession, type FormSessionOptions } from '@halogenhq/core/form-session';
import { useEffect, useLayoutEffect, useState } from 'react';
import { useSnapshot } from '@/hooks/use-snapshot';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

export type UseFormStoreOptions = Omit<FormSessionOptions, 't' | 'notify'>;

// The store is one object for the component's life, which draws nothing again as the form changes: `useFormSelector`
// follows what a component shows of it.
export function useFormStore(options: UseFormStoreOptions): FormStore {
    const t = useTranslator();
    const all: FormSessionOptions = { ...options, t, notify: toast };
    const [session] = useState<FormSession>(() => createFormSession(all));
    useLayoutEffect(() => session.setOptions(all));
    // A session that nothing follows sends no change and keeps no draft.
    useEffect(() => session.subscribe(() => {}), [session]);
    return session;
}

// `shown` is the store as `form` has it, which `select` reads in place of the store itself.
export function useFormSelector<Selected>(form: HostForm, select: (form: HostFormSnapshot) => Selected): Selected;
export function useFormSelector<Selected>(
    store: FormStore,
    select: (form: FormSnapshot, shown: FormStore) => Selected,
): Selected;
export function useFormSelector<Selected>(
    from: FormStore | HostForm,
    select: (form: FormSnapshot, shown: FormStore) => Selected,
): Selected {
    const store = from as FormStore;
    return useSnapshot(store, (form) => select(form, storeAt(store, form)));
}

export function useFormField(store: FormStore, name: string): FieldSnapshot {
    return useFormSelector(store, (_, shown) => shown.getField(name));
}
