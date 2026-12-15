import { sameItems, type FieldSnapshot, type FormSnapshot, type FormStore } from '@halogenhq/core';
import { createFormSession, type FormSession, type FormSessionOptions } from '@halogenhq/core/form-session';
import { useEffect, useLayoutEffect, useMemo, useState, useSyncExternalStore } from 'react';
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

// Draws the component again once what `select` returns changes. A list that it builds counts as the same while its
// items are.
export function useFormSelector<Selected>(store: FormStore, select: (form: FormSnapshot) => Selected): Selected {
    const read = useMemo(() => reader(store, select), [store, select]);
    return useSyncExternalStore(store.subscribe, read, read);
}

export function useFormField(store: FormStore, name: string): FieldSnapshot {
    const read = () => store.getField(name);
    return useSyncExternalStore(store.subscribe, read, read);
}

// `useSyncExternalStore` takes a snapshot that stays the same until the store changes.
function reader<Selected>(store: FormStore, select: (form: FormSnapshot) => Selected): () => Selected {
    let last: { form: FormSnapshot; selected: Selected } | undefined;
    return () => {
        const form = store.getSnapshot();
        if (last?.form === form) return last.selected;
        const selected = select(form);
        last = { form, selected: last && isSame(last.selected, selected) ? last.selected : selected };
        return last.selected;
    };
}

function isSame(a: unknown, b: unknown) {
    return Array.isArray(a) && Array.isArray(b) ? sameItems(a, b) : Object.is(a, b);
}
