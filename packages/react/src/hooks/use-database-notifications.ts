import { isWriting, type Action, type DatabaseNotification } from '@halogenhq/core';
import { router, usePage, usePoll } from '@inertiajs/react';
import { useEffect, useRef, useState, type MouseEvent } from 'react';
import { announce } from '@ui-sdk/core';
import { isPanelUrl } from '@/components/actions/action-trigger';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';
import { useIsWriting } from '@/lib/writes';

const LIST = 'databaseNotifications';
const COUNT = 'unreadDatabaseNotificationsCount';

/**
 * The user's unread count, which every page carries and the bell reloads alone every `pollingInterval` milliseconds,
 * never while a write is in flight (see `isWriting`). UI SDK's live region reads out a rise that a poll finds.
 */
export function useUnreadDatabaseNotificationsCount(pollingInterval: number | null | undefined): number {
    const t = useTranslator();
    const count = usePage().props.unreadDatabaseNotificationsCount ?? 0;
    const current = useRef(count);
    current.current = count;
    const poll = usePoll(
        pollingInterval ?? 0,
        () => {
            const before = current.current;
            return {
                only: [COUNT],
                onSuccess: (page) => {
                    const after = page.props.unreadDatabaseNotificationsCount ?? 0;
                    if (after > before) announce(t('notifications.unread', { count: after }));
                },
            };
        },
        { autoStart: !!pollingInterval },
    );
    const writing = useIsWriting();
    useEffect(() => {
        if (!pollingInterval) return;
        if (writing) poll.stop();
        else poll.start();
    }, [pollingInterval, writing]);
    return count;
}

type Write = {
    method: 'patch' | 'delete';
    url: string;
    read?: boolean;
    /** The drawer's list after the change. */
    update: (notifications: DatabaseNotification[]) => DatabaseNotification[];
    /** Whether the change reaches every notification, those the drawer hasn't loaded too, which leaves none unread. */
    all?: boolean;
    onFinish?: () => void;
};

const unread = (notifications: DatabaseNotification[]) =>
    notifications.filter((notification) => !notification.readAt).length;

/**
 * The user's notifications in the open drawer, which it asks for each time it opens and again when the count rises,
 * after any write in flight, and the changes to them. Each change shows at once in the list and the count, as an
 * optimistic visit that rolls back, with a toast, when the server refuses it.
 */
export function useDatabaseNotifications(open: boolean) {
    const { props } = usePage();
    const t = useTranslator();
    const base = `${props.panel.path}/database-notifications`;
    const count = props.unreadDatabaseNotificationsCount ?? 0;
    const writing = useIsWriting();

    const requested = useRef(false);
    // The page keeps the list that an earlier opening loaded, which may be out of date, so it shows once this one's
    // own load lands.
    const [loaded, setLoaded] = useState(false);
    const load = () => {
        requested.current = true;
        router.reload({ only: [LIST], reset: [LIST], preserveErrors: true, onFinish: () => setLoaded(true) });
    };
    // Per opening rather than per mount: a drawer reopened while it still closes keeps its content mounted, though the
    // visit that closed it may have left the page whose list it loaded.
    useEffect(() => {
        if (!open) {
            requested.current = false;
            return;
        }
        if (requested.current || writing || isWriting()) return;
        setLoaded(false);
        load();
    }, [open, writing]);
    const seen = useRef(count);
    useEffect(() => {
        const rose = count > seen.current;
        seen.current = count;
        if (rose && requested.current && !isWriting()) load();
    }, [count]);

    const fail = () => {
        void toast({ status: 'danger', title: t('notifications.failed') });
        return false;
    };
    const write = ({ method, url, read, update, all, onFinish }: Write) =>
        router.visit(url, {
            method,
            data: read === undefined ? {} : { read },
            only: [COUNT],
            preserveScroll: true,
            preserveState: true,
            optimistic: (current) => {
                const before = current.databaseNotifications?.data ?? [];
                const after = update(before);
                const total = current.unreadDatabaseNotificationsCount ?? 0;
                return {
                    [LIST]: current.databaseNotifications && { ...current.databaseNotifications, data: after },
                    [COUNT]: all ? 0 : Math.max(0, total + unread(after) - unread(before)),
                };
            },
            onHttpException: fail,
            onNetworkError: fail,
            onFinish,
        });

    const mark = (target: DatabaseNotification, read: boolean, onFinish?: () => void) => {
        const readAt = read ? new Date().toISOString() : undefined;
        write({
            method: 'patch',
            url: `${base}/${target.id}`,
            read,
            update: (notifications) =>
                notifications.map((notification) =>
                    notification.id === target.id ? { ...notification, readAt } : notification,
                ),
            onFinish,
        });
    };

    return {
        notifications: loaded ? props.databaseNotifications?.data : undefined,
        count,
        mark,
        remove: (target: DatabaseNotification) =>
            write({
                method: 'delete',
                url: `${base}/${target.id}`,
                update: (notifications) => notifications.filter((notification) => notification.id !== target.id),
            }),
        markAllAsRead: () => {
            const readAt = new Date().toISOString();
            write({
                method: 'patch',
                url: base,
                update: (notifications) =>
                    notifications.map((notification) => ({ ...notification, readAt: notification.readAt ?? readAt })),
                all: true,
            });
        },
        clear: () => write({ method: 'delete', url: base, update: () => [], all: true }),
        /**
         * Marks the notification as its action asks, then opens the action's URL or sends its `run`: after the write
         * when the URL replaces the page or the run visits, either of which would otherwise cut the write short, and
         * at once in a new tab.
         */
        open: (target: DatabaseNotification, action: Action, event: MouseEvent, run?: () => void) => {
            const read = action.shouldMarkAsRead ? true : action.shouldMarkAsUnread ? false : null;
            if (read === null || read === !!target.readAt) return run?.();
            if (run) return mark(target, read, run);
            const url = action.url;
            if (!url || action.shouldOpenUrlInNewTab) return mark(target, read);
            event.preventDefault();
            mark(target, read, () =>
                isPanelUrl(url, props.panel.path) ? router.visit(url) : window.location.assign(url),
            );
        },
    };
}
