import { createActionModal, type ActionModalOptions, type LoadedModal } from '@halogenhq/core/action-run';
import { computed, watch, watchEffect, type ComputedRef } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { useSnapshot } from '@/lib/use-snapshot';

type Options = Omit<ActionModalOptions, 'key' | 't' | 'notify'> & {
    // Whether the modal depends on its record, or else shows nothing of it.
    loads: boolean;
    key: string | undefined;
    open: boolean;
};

// A runner keeps one modal for all its actions, so what an earlier one read isn't this one's.
const UNREAD: LoadedModal = { loading: false };

// What the modal of `action` shows of the record `key`, which core's `createActionModal` reads each time it opens.
export function useActionModal(options: () => Options): ComputedRef<LoadedModal> {
    const t = useTranslator();
    const all = (): ActionModalOptions => {
        const { loads: _loads, key, open: _open, ...rest } = options();
        return { ...rest, key: key ?? '', t, notify: toast };
    };
    const session = createActionModal(all());
    watchEffect(() => session.setOptions(all()));
    watch(
        () => {
            const { loads, open, key, resourceUrl, action } = options();
            return [loads && open && key !== undefined, resourceUrl, action, key] as const;
        },
        ([reads], _, onCleanup) => {
            if (!reads) return;
            const stop = session.load();
            if (stop) onCleanup(stop);
        },
        { flush: 'post', immediate: !import.meta.env.SSR },
    );
    const loaded = useSnapshot(session, (state) => state);
    return computed(() => (options().loads ? loaded.value : UNREAD));
}
