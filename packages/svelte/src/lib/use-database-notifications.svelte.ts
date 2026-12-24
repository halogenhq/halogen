import type { Action, DatabaseNotification } from '@halogenhq/core';
import { createDatabaseNotifications } from '@halogenhq/core/database-notifications';
import { usePage } from '@inertiajs/svelte';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context.svelte';
import { toast } from '@/lib/toast';
import { useSession } from '@/lib/use-session.svelte';
import { useSnapshot } from '@/lib/use-snapshot.svelte';

// The drawer's list and what changes it, which core's `createDatabaseNotifications` runs.
export function useDatabaseNotifications(open: () => boolean) {
    const page = usePage();
    const panel = usePanel();
    const t = useTranslator();
    const count = $derived(page.props.unreadDatabaseNotificationsCount ?? 0);
    const session = useSession(createDatabaseNotifications, () => ({
        panelPath: panel.current.path,
        t,
        notify: toast,
        open: open(),
        count,
    }));
    const loaded = useSnapshot(session, (snapshot) => snapshot.loaded);
    return {
        get notifications() {
            return loaded.current ? page.props.databaseNotifications?.data : undefined;
        },
        get count() {
            return count;
        },
        mark: session.mark,
        remove: session.remove,
        markAllAsRead: session.markAllAsRead,
        clear: session.clear,
        open: (target: DatabaseNotification, action: Action, event: MouseEvent, run?: () => void) => {
            if (session.openAction(target, action, run)) event.preventDefault();
        },
    };
}
