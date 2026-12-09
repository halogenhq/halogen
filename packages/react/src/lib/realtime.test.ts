// @vitest-environment jsdom
import { router } from '@inertiajs/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { connectRealtime } from '@/lib/realtime';

vi.mock('pusher-js', () => ({
    default: class {
        connection = { socket_id: '1.2', bind: () => {}, unbind: () => {} };
        subscribe = () => ({ bind: () => {}, unbind: () => {} });
        channel = () => undefined;
        unsubscribe = () => {};
    },
}));

/** A visit that starts, or that finishes on a page with `only` of its props, as the router tells the page. */
function visit(event: 'start' | 'finish', method: string, only: string[] = []) {
    const detail = { visit: { method, only, completed: event === 'finish' } };
    document.dispatchEvent(new CustomEvent(`inertia:${event}`, { detail }));
}

/** An event on one of the page's channels that feeds `props`; whether Inertia goes on to reload them itself. */
function broadcast(props: string[]) {
    const detail = {
        props,
        channel: { type: 'private', name: 'App.Models.User.1' },
        event: 'halogen.run',
        payload: {},
    };
    return document.dispatchEvent(new CustomEvent('inertia:live', { cancelable: true, detail }));
}

afterEach(() => vi.restoreAllMocks());

describe('connectRealtime', () => {
    it('reloads what events feed during a write once the write lands, together', async () => {
        await connectRealtime({ key: 'key', wsHost: 'ws', wsPort: 8080, forceTls: false, authEndpoint: '/auth' });
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});

        expect(broadcast(['queuedRuns']), 'with no write in flight, Inertia reloads the props').toBe(true);

        visit('start', 'post');
        expect(broadcast(['queuedRuns']), 'a write holds the reload back').toBe(false);
        expect(broadcast(['queuedRuns', 'unreadDatabaseNotificationsCount'])).toBe(false);
        await Promise.resolve();
        expect(reload).not.toHaveBeenCalled();

        visit('finish', 'post', ['records']);
        await vi.waitFor(() => expect(reload).toHaveBeenCalledTimes(1));
        expect(reload).toHaveBeenCalledWith({
            only: ['queuedRuns', 'unreadDatabaseNotificationsCount'],
            preserveErrors: true,
        });
    });

    it('reloads nothing that the page a write lands on brought back', async () => {
        await connectRealtime({ key: 'key', wsHost: 'ws', wsPort: 8080, forceTls: false, authEndpoint: '/auth' });
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});

        visit('start', 'patch');
        broadcast(['records', 'queuedRuns']);
        visit('finish', 'patch', ['records']);
        await vi.waitFor(() => expect(reload).toHaveBeenCalledTimes(1));
        expect(reload, 'a partial page').toHaveBeenCalledWith({ only: ['queuedRuns'], preserveErrors: true });

        visit('start', 'post');
        broadcast(['records', 'queuedRuns']);
        visit('finish', 'post');
        await new Promise((resolve) => setTimeout(resolve));
        expect(reload, 'a whole page').toHaveBeenCalledTimes(1);
    });
});
