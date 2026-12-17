import { createListSession, type ListSession, type ListSessionOptions } from '@halogenhq/core/table';
import { useEffect, useLayoutEffect, useState } from 'react';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';

// One object for the list's life.
export function useListSession(options: Omit<ListSessionOptions, 'owner' | 't'>): ListSession {
    const panel = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    const all = { ...options, owner: { auth, panel }, t };
    const [session] = useState(() => createListSession(all));
    useLayoutEffect(() => session.setOptions(all));
    useEffect(() => session.start(), [session]);
    return session;
}
