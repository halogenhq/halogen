import {
    createFormSession,
    type FormSession,
    type FormSessionOptions,
    type FormStore,
} from '@halogenhq/core/form-session';
import { useState, useSyncExternalStore } from 'react';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

export type UseFormStoreOptions = Omit<FormSessionOptions, 't' | 'notify'>;

// The session takes each render's options without a notification, as TanStack Table's adapter does, so an endpoint
// written inline doesn't rebuild the snapshot.
export function useFormStore(options: UseFormStoreOptions): FormStore {
    const t = useTranslator();
    const all: FormSessionOptions = { ...options, t, notify: toast };
    const [session] = useState<FormSession>(() => createFormSession(all));
    session.setOptions(all);
    return useSyncExternalStore(session.subscribe, session.getSnapshot);
}
