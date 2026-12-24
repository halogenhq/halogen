import { createActionModal, type ActionModalOptions, type LoadedModal } from '@halogenhq/core/action-run';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { useSession } from '@/lib/use-session.svelte';
import { useSnapshot, type Current } from '@/lib/use-snapshot.svelte';

// What the modal of an action shows of its record, which core's `createActionModal` reads each time it opens.
export function useActionModal(options: () => Omit<ActionModalOptions, 't' | 'notify'>): Current<LoadedModal> {
    const t = useTranslator();
    const session = useSession(createActionModal, () => ({ ...options(), t, notify: toast }));
    return useSnapshot(session, (loaded) => loaded);
}
