import { createListSession, type ListSession, type ListSessionOptions } from '@halogenhq/core/table';
import { useTranslator } from '@/lib/i18n';
import { useAuth, usePanel } from '@/lib/panel-context.svelte';
import { useSession } from '@/lib/use-session.svelte';

// One object for the list's life.
export function useListSession(options: () => Omit<ListSessionOptions, 'owner' | 't'>): ListSession {
    const panel = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    return useSession(createListSession, () => ({
        ...options(),
        owner: { auth: auth.current, panel: panel.current },
        t,
    }));
}
