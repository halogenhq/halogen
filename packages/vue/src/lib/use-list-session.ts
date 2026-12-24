import { createListSession, type ListSession, type ListSessionOptions } from '@halogenhq/core/table';
import { watchEffect } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context';
import { useWhileMounted } from '@/lib/use-while-mounted';

// One object for the list's life.
export function useListSession(options: () => Omit<ListSessionOptions, 'owner' | 't'>): ListSession {
    const panel = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    const all = (): ListSessionOptions => ({ ...options(), owner: { auth: auth.value, panel: panel.value }, t });
    const session = createListSession(all());
    watchEffect(() => session.setOptions(all()));
    useWhileMounted(session.start);
    return session;
}
