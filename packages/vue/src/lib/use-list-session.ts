import { createListSession, type ListSession, type ListSessionOptions } from '@halogenhq/core/table';
import { watchEffect, watchPostEffect } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';

// One object for the list's life.
export function useListSession(options: () => Omit<ListSessionOptions, 'owner' | 't'>): ListSession {
    const panel = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    const all = (): ListSessionOptions => ({ ...options(), owner: { auth: auth.value, panel: panel.value }, t });
    const session = createListSession(all());
    watchEffect(() => session.setOptions(all()));
    watchPostEffect((onCleanup) => onCleanup(session.start()));
    return session;
}
