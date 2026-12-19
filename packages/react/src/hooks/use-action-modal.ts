import { createActionModal, type ActionModalOptions, type LoadedModal } from '@halogenhq/core/action-run';
import { useEffect, useLayoutEffect, useState, useSyncExternalStore } from 'react';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

// What the modal of an action shows of its record, which core's `createActionModal` reads each time it opens.
export function useActionModal(options: Omit<ActionModalOptions, 't' | 'notify'>): LoadedModal {
    const t = useTranslator();
    const all = { ...options, t, notify: toast };
    const [session] = useState(() => createActionModal(all));
    useLayoutEffect(() => session.setOptions(all));
    useEffect(() => session.start(), [session]);
    return useSyncExternalStore(session.subscribe, session.getSnapshot, session.getSnapshot);
}
