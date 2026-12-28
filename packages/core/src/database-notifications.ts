/** @module @internal */

// `@halogenhq/core/database-notifications`: the drawer of the notifications that the panel keeps for the user.
import { router } from '@inertiajs/core';
import type { Action, DatabaseNotification, Notification, SharedProps } from './contract.gen';
import type { Translator } from './i18n';
import { isPanelUrl } from './url';
import { isWriting, subscribeToVisits } from './writes';

const LIST = 'databaseNotifications';
const COUNT = 'unreadDatabaseNotificationsCount';

export type DatabaseNotificationsOptions = {
    panelPath: string;
    t: Translator;
    // Shows that a change of the list failed.
    notify: (notification: Notification) => void;
    // Whether the drawer is open.
    open: boolean;
    // The page's count of the unread ones.
    count: number;
};

type DatabaseNotificationsSnapshot = {
    // Whether the page's list is this opening's, rather than one that an earlier opening loaded and that may be out of
    // date.
    loaded: boolean;
};

type DatabaseNotifications = {
    subscribe: (listener: () => void) => () => void;
    // The same object until something changes.
    getSnapshot: () => DatabaseNotificationsSnapshot;
    // A renderer sets them after each of its renders.
    setOptions: (options: DatabaseNotificationsOptions) => void;
    // Once the drawer shows, until the function that it returns runs.
    start: () => () => void;
    mark: (target: DatabaseNotification, read: boolean, onFinish?: () => void) => void;
    remove: (target: DatabaseNotification) => void;
    markAllAsRead: () => void;
    clear: () => void;
    // Marks the notification as its action asks, then opens the action's URL or sends its `run`. Answers whether the
    // caller keeps the browser from following the action's link, which then opens once the mark is saved.
    openAction: (target: DatabaseNotification, action: Action, run?: () => void) => boolean;
};

type Write = {
    method: 'patch' | 'delete';
    url: string;
    read?: boolean;
    // The drawer's list after the change.
    update: (notifications: DatabaseNotification[]) => DatabaseNotification[];
    // Reaches the notifications that the drawer hasn't loaded too, which leaves none unread.
    all?: boolean;
    onFinish?: () => void;
};

const unread = (notifications: DatabaseNotification[]) =>
    notifications.filter((notification) => !notification.readAt).length;

// The drawer asks for the list each time it opens and again when the count rises, after any write in flight. Each change
// shows at once, as an optimistic visit that rolls back, with a toast, when the server refuses it.
export function createDatabaseNotifications(initial: DatabaseNotificationsOptions): DatabaseNotifications {
    const listeners = new Set<() => void>();
    let options = initial;
    let snapshot: DatabaseNotificationsSnapshot = { loaded: false };
    // Per opening rather than per mount: a drawer reopened while it still closes keeps its content mounted, though the
    // visit that closed it may have left the page whose list it loaded.
    let requested = false;
    let seen = initial.count;
    let started = false;

    const show = (loaded: boolean) => {
        if (snapshot.loaded === loaded) return;
        snapshot = { loaded };
        listeners.forEach((listener) => listener());
    };
    const base = () => `${options.panelPath}/database-notifications`;
    const load = () => {
        requested = true;
        router.reload({ only: [LIST], reset: [LIST], preserveErrors: true, onFinish: () => show(true) });
    };
    const opens = () => {
        if (!options.open) requested = false;
        else if (!requested && !isWriting()) {
            show(false);
            load();
        }
    };

    const fail = () => {
        options.notify({ status: 'danger', title: options.t('notifications.failed') });
        return false;
    };
    const write = ({ method, url, read, update, all, onFinish }: Write) =>
        router.visit(url, {
            method,
            data: read === undefined ? {} : { read },
            only: [COUNT],
            preserveScroll: true,
            preserveState: true,
            optimistic: (props) => {
                const current = props as Partial<SharedProps>;
                const before = current.databaseNotifications?.data ?? [];
                const after = update(before);
                const total = current.unreadDatabaseNotificationsCount ?? 0;
                return {
                    [LIST]: current.databaseNotifications && { ...current.databaseNotifications, data: after },
                    [COUNT]: all ? 0 : Math.max(0, total + unread(after) - unread(before)),
                };
            },
            // `followSession` answers an ended session.
            onHttpException: ({ status }) => (status === 401 ? undefined : fail()),
            onNetworkError: fail,
            onFinish,
        });
    const mark = (target: DatabaseNotification, read: boolean, onFinish?: () => void) => {
        const readAt = read ? new Date().toISOString() : undefined;
        write({
            method: 'patch',
            url: `${base()}/${target.id}`,
            read,
            update: (notifications) =>
                notifications.map((notification) =>
                    notification.id === target.id ? { ...notification, readAt } : notification,
                ),
            onFinish,
        });
    };

    return {
        subscribe: (listener) => {
            listeners.add(listener);
            return () => listeners.delete(listener);
        },
        getSnapshot: () => snapshot,
        setOptions: (next) => {
            const opened = next.open !== options.open;
            options = next;
            const rose = next.count > seen;
            seen = next.count;
            if (!started) return;
            if (opened) opens();
            if (rose && requested && !isWriting()) load();
        },
        start: () => {
            started = true;
            const stop = subscribeToVisits(opens);
            opens();
            return () => {
                started = false;
                stop();
            };
        },
        mark,
        remove: (target) =>
            write({
                method: 'delete',
                url: `${base()}/${target.id}`,
                update: (notifications) => notifications.filter((notification) => notification.id !== target.id),
            }),
        markAllAsRead: () => {
            const readAt = new Date().toISOString();
            write({
                method: 'patch',
                url: base(),
                update: (notifications) =>
                    notifications.map((notification) => ({ ...notification, readAt: notification.readAt ?? readAt })),
                all: true,
            });
        },
        clear: () => write({ method: 'delete', url: base(), update: () => [], all: true }),
        // After the write when the URL replaces the page or the run visits, either of which would otherwise cut the
        // write short.
        openAction: (target, action, run) => {
            const read = action.markAsRead ? true : action.markAsUnread ? false : null;
            if (read === null || read === !!target.readAt) {
                run?.();
                return false;
            }
            if (run) {
                mark(target, read, run);
                return false;
            }
            const url = action.url;
            if (!url || action.openUrlInNewTab) {
                mark(target, read);
                return false;
            }
            const { panelPath } = options;
            mark(target, read, () => (isPanelUrl(url, panelPath) ? router.visit(url) : window.location.assign(url)));
            return true;
        },
    };
}
