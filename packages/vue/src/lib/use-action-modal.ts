import { createActionModal, type ActionModalOptions, type LoadedModal } from '@halogenhq/core/action-run';
import { watchEffect, type ComputedRef } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { useSnapshot } from '@/lib/use-snapshot';
import { useWhileMounted } from '@/lib/use-while-mounted';

// What the modal of an action shows of its record, which core's `createActionModal` reads each time it opens.
export function useActionModal(options: () => Omit<ActionModalOptions, 't' | 'notify'>): ComputedRef<LoadedModal> {
    const t = useTranslator();
    const all = (): ActionModalOptions => ({ ...options(), t, notify: toast });
    const session = createActionModal(all());
    watchEffect(() => session.setOptions(all()));
    useWhileMounted(session.start);
    return useSnapshot(session, (loaded) => loaded);
}
