import type { FieldSnapshot, FormSnapshot, FormStore } from '@halogenhq/core';
import { createFormSession, type FormSession, type FormSessionOptions } from '@halogenhq/core/form-session';
import { watchEffect, watchPostEffect, type Ref } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { useSnapshot } from '@/lib/use-snapshot';

export type UseFormStoreOptions = Omit<FormSessionOptions, 't' | 'notify'>;

// The store is one object for the component's life, which renders nothing again as the form changes:
// `useFormSelector` follows what a component shows of it.
export function useFormStore(options: () => UseFormStoreOptions): FormStore {
    const t = useTranslator();
    const all = (): FormSessionOptions => ({ ...options(), t, notify: toast });
    const session: FormSession = createFormSession(all());
    watchEffect(() => session.setOptions(all()));
    // A session that nothing follows sends no change and keeps no draft.
    watchPostEffect((onCleanup) => onCleanup(session.subscribe(() => {})));
    return session;
}

export function useFormSelector<Selected>(
    store: FormStore,
    select: (form: FormSnapshot) => Selected,
): Readonly<Ref<Selected>> {
    return useSnapshot(store, select);
}

export function useFormField(store: FormStore, name: string): Readonly<Ref<FieldSnapshot>> {
    return useSnapshot({ subscribe: store.subscribe, getSnapshot: () => store.getField(name) }, (field) => field);
}
