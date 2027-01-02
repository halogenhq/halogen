// @vitest-environment jsdom
import { router, type VisitOptions } from '@inertiajs/core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Action, DatabaseNotification } from './contract.gen';
import { createDatabaseNotifications, type DatabaseNotificationsOptions } from './database-notifications';
import type { Translator } from './i18n';
import { trackVisits } from './writes';

const reload = vi.spyOn(router, 'reload');
const visit = vi.spyOn(router, 'visit');
const notify = vi.fn();
let stops: (() => void)[] = [];

const stored = (id: string, readAt?: string) => ({ id, readAt, notification: { title: id } }) as DatabaseNotification;
const action = (rest: Partial<Action>): Action => ({
    name: 'open',
    label: 'Open',
    requiresConfirmation: false,
    ...rest,
});

function drawer(given: Partial<DatabaseNotificationsOptions> = {}) {
    let options: DatabaseNotificationsOptions = {
        panelPath: '/admin',
        t: ((key: string) => key) as unknown as Translator,
        notify,
        open: false,
        count: 0,
        ...given,
    };
    const session = createDatabaseNotifications(options);
    stops.push(session.start());
    return {
        session,
        show: (next: Partial<DatabaseNotificationsOptions>) => {
            options = { ...options, ...next };
            session.setOptions(options);
        },
    };
}

const asked = () => visit.mock.lastCall as unknown as [string, VisitOptions];
const fire = (name: string, method = 'patch') =>
    document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail: { visit: { method } } }));

beforeEach(() => {
    reload.mockImplementation(() => {});
    visit.mockImplementation(() => {});
    stops.push(trackVisits());
});

afterEach(() => {
    stops.forEach((stop) => stop());
    stops = [];
    vi.clearAllMocks();
});

describe('createDatabaseNotifications', () => {
    it('loads the list each time the drawer opens, and shows it once that load has come', () => {
        const { session, show } = drawer();
        expect(reload).not.toHaveBeenCalled();
        show({ open: true });
        expect(reload).toHaveBeenCalledOnce();
        expect(reload.mock.lastCall![0]).toMatchObject({
            only: ['databaseNotifications'],
            reset: ['databaseNotifications'],
        });
        expect(session.getSnapshot().loaded).toBe(false);
        reload.mock.lastCall![0]!.onFinish?.({} as never);
        expect(session.getSnapshot().loaded).toBe(true);

        show({ open: false });
        show({ open: true });
        expect(reload).toHaveBeenCalledTimes(2);
        expect(session.getSnapshot().loaded, "the earlier opening's list may be out of date").toBe(false);
    });

    it('waits for a write in flight, and loads again as the count rises while the drawer is open', () => {
        const { show } = drawer();
        fire('start');
        show({ open: true });
        expect(reload).not.toHaveBeenCalled();
        fire('finish');
        expect(reload).toHaveBeenCalledOnce();
        show({ count: 2 });
        expect(reload).toHaveBeenCalledTimes(2);
        show({ count: 1 });
        expect(reload).toHaveBeenCalledTimes(2);
    });

    it('shows each change at once, and its refusal as a toast', () => {
        const { session } = drawer();
        session.mark(stored('a'), true);
        const [url, options] = asked();
        expect(url).toBe('/admin/database-notifications/a');
        expect(options).toMatchObject({
            method: 'patch',
            data: { read: true },
            only: ['unreadDatabaseNotificationsCount'],
        });
        const page = {
            databaseNotifications: { data: [stored('a'), stored('b')] },
            unreadDatabaseNotificationsCount: 5,
        };
        const optimistic = options.optimistic?.(page as never) as typeof page;
        expect(optimistic.databaseNotifications.data.map(({ readAt }) => !!readAt)).toEqual([true, false]);
        expect(optimistic.unreadDatabaseNotificationsCount, 'one fewer of all the unread').toBe(4);

        session.markAllAsRead();
        expect((asked()[1].optimistic!(page as never) as typeof page).unreadDatabaseNotificationsCount).toBe(0);
        session.clear();
        expect(asked()).toMatchObject(['/admin/database-notifications', { method: 'delete' }]);

        expect(asked()[1].onHttpException?.({ status: 403, headers: {} } as never)).toBe(false);
        expect(notify).toHaveBeenCalledExactlyOnceWith({ status: 'danger', title: 'notifications.failed' });
        expect(asked()[1].onHttpException?.({ status: 401, headers: {} } as never), 'an ended session').toBeUndefined();
    });

    it("marks a notification as its action asks before it follows the action's link", () => {
        const { session } = drawer();
        const run = vi.fn();
        expect(session.openAction(stored('a'), action({ url: '/admin/posts/7' }))).toBe(false);
        expect(visit, 'an action that marks nothing').not.toHaveBeenCalled();

        expect(session.openAction(stored('a'), action({ markAsRead: true, url: '/admin/posts/7' }))).toBe(true);
        asked()[1].onFinish?.({} as never);
        expect(asked()[0], 'a link of the panel, after the mark').toBe('/admin/posts/7');

        expect(session.openAction(stored('b', 'yesterday'), action({ markAsUnread: true }), run)).toBe(false);
        expect(run).not.toHaveBeenCalled();
        asked()[1].onFinish?.({} as never);
        expect(run).toHaveBeenCalledOnce();

        expect(
            session.openAction(
                stored('c'),
                action({ markAsRead: true, url: 'https://example.com', openUrlInNewTab: true }),
            ),
        ).toBe(false);
    });
});
