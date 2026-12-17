import type { Action, DatabaseNotification } from '@halogenhq/core';
import { createDatabaseNotifications } from '@halogenhq/core/database-notifications';
import { usePage } from '@inertiajs/react';
import { useEffect, useLayoutEffect, useState, type MouseEvent } from 'react';
import { useSnapshot } from '@/hooks/use-snapshot';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';
import { toast } from '@/lib/toast';

// The drawer's list and what changes it, which core's `createDatabaseNotifications` runs.
export function useDatabaseNotifications(open: boolean) {
    const { props } = usePage();
    const panel = usePanel();
    const t = useTranslator();
    const count = props.unreadDatabaseNotificationsCount ?? 0;
    const options = { panelPath: panel.path, t, notify: toast, open, count };
    const [session] = useState(() => createDatabaseNotifications(options));
    useLayoutEffect(() => session.setOptions(options));
    useEffect(() => session.start(), [session]);
    const { loaded } = useSnapshot(session, (snapshot) => snapshot);
    return {
        notifications: loaded ? props.databaseNotifications?.data : undefined,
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
