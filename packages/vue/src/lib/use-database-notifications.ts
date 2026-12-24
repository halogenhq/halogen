import type { Action, DatabaseNotification } from '@halogenhq/core';
import { createDatabaseNotifications } from '@halogenhq/core/database-notifications';
import { usePage } from '@inertiajs/vue3';
import { computed, toValue, watchEffect, type MaybeRefOrGetter } from 'vue';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { toast } from '@/lib/toast';
import { useSnapshot } from '@/lib/use-snapshot';
import { useWhileMounted } from '@/lib/use-while-mounted';

// The drawer's list and what changes it, which core's `createDatabaseNotifications` runs.
export function useDatabaseNotifications(open: MaybeRefOrGetter<boolean>) {
    const page = usePage();
    const panel = usePanel();
    const t = useTranslator();
    const count = computed(() => page.props.unreadDatabaseNotificationsCount ?? 0);
    const options = () => ({ panelPath: panel.value.path, t, notify: toast, open: toValue(open), count: count.value });
    const session = createDatabaseNotifications(options());
    watchEffect(() => session.setOptions(options()));
    useWhileMounted(session.start);
    const loaded = useSnapshot(session, (snapshot) => snapshot.loaded);
    return {
        notifications: computed(() => (loaded.value ? page.props.databaseNotifications?.data : undefined)),
        count,
        mark: session.mark,
        remove: session.remove,
        markAllAsRead: session.markAllAsRead,
        clear: session.clear,
        open: (target: DatabaseNotification, action: Action, event: MouseEvent, run?: () => void) => {
            if (session.openAction(target, action, run)) event.preventDefault();
        },
    };
}
