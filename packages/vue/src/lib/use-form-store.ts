import type { FieldSnapshot, FormSnapshot, FormStore } from '@halogenhq/core';
import { createFormSession, type FormSession, type FormSessionOptions } from '@halogenhq/core/form-session';
import { toValue, watchEffect, type ComputedRef, type MaybeRefOrGetter } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { useSnapshot } from '@/lib/use-snapshot';
import { useWhileMounted } from '@/lib/use-while-mounted';

export type UseFormStoreOptions = Omit<FormSessionOptions, 't' | 'notify'>;

// The store is one object for the component's life, which renders nothing again as the form changes:
// `useFormSelector` follows what a component shows of it.
export function useFormStore(options: () => UseFormStoreOptions): FormStore {
    const t = useTranslator();
    const all = (): FormSessionOptions => ({ ...options(), t, notify: toast });
    const session: FormSession = createFormSession(all());
    watchEffect(() => session.setOptions(all()));
    // A session that nothing follows sends no change and keeps no draft.
    useWhileMounted(() => session.subscribe(() => {}));
    return session;
}

export function useFormSelector<Selected>(
    store: FormStore,
    select: (form: FormSnapshot) => Selected,
): ComputedRef<Selected> {
    return useSnapshot(store, select);
}

export function useFormField(store: FormStore, name: MaybeRefOrGetter<string>): ComputedRef<FieldSnapshot> {
    return useSnapshot(store, () => store.getField(toValue(name)));
}
