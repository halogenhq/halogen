import { createActionModal, type ActionModalOptions, type LoadedModal } from '@halogenhq/core/action-run';
import { useEffect, useLayoutEffect, useState, useSyncExternalStore } from 'react';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

type Options = Omit<ActionModalOptions, 'key' | 't' | 'notify'> & {
    // Whether the modal depends on its record, or else shows nothing of it.
    loads: boolean;
    key: string | undefined;
    open: boolean;
};

// A runner keeps one modal for all its actions, so what an earlier one read isn't this one's.
const UNREAD: LoadedModal = { loading: false };

// What the modal of `action` shows of the record `key`, which core's `createActionModal` reads each time it opens.
export function useActionModal({ loads, key, open, ...options }: Options): LoadedModal {
    const t = useTranslator();
    const all = { ...options, key: key ?? '', t, notify: toast };
    const [session] = useState(() => createActionModal(all));
    useLayoutEffect(() => session.setOptions(all));
    const reads = loads && open && key !== undefined;
    const { resourceUrl, action } = options;
    useEffect(() => (reads ? session.load() : undefined), [session, reads, resourceUrl, action, key]);
    const loaded = useSyncExternalStore(session.subscribe, session.getSnapshot, session.getSnapshot);
    return loads ? loaded : UNREAD;
}
