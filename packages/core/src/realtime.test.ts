// @vitest-environment jsdom
import { http, router } from '@inertiajs/core';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { NOTIFICATION } from './broadcast-events';
import type { Broadcasting } from './contract.gen';
import { memberSignal } from './member-signal';
import { createRealtime } from './realtime';
import { followSession } from './session-ended';
import { isSocketLost, setSocketLost } from './socket';
import { trackVisits } from './writes';

type Authorize = (
    params: { socketId: string; channelName: string },
    callback: (error: Error | null, data: unknown) => void,
) => void;

type Connection = { previous: string; current: string };
type OnStatusChange = (refresh: (isConnected: boolean) => void) => () => void;

const settings = vi.hoisted(() => ({
    authorize: undefined as Authorize | undefined,
    connection: undefined as ((states: Connection) => void) | undefined,
    onStatusChange: undefined as OnStatusChange | undefined,
}));

vi.mock('pusher-js', () => ({
    default: class {
        connection = {
            socket_id: '1.2',
            bind: (event: string, follow: (states: Connection) => void) => {
                if (event === 'state_change') settings.connection = follow;
            },
            unbind: () => {},
        };

        constructor(_key: string, options: { channelAuthorization: { customHandler: Authorize } }) {
            settings.authorize = options.channelAuthorization.customHandler;
        }

        subscribe = () => ({ bind: () => {}, unbind: () => {} });

        channel = () => undefined;

        unsubscribe = () => {};
    },
}));

vi.mock('@inertiajs/core', async (original) => ({
    ...(await original<typeof import('@inertiajs/core')>()),
    configureLive: ({ onStatusChange }: { onStatusChange: OnStatusChange }) => {
        settings.onStatusChange = onStatusChange;
    },
}));

// One connection, as a renderer keeps it.
const notify = vi.fn();
const realtime = createRealtime({ notify });
let stops: (() => void)[] = [];

const broadcasting = (authEndpoint: string): Broadcasting => ({
    key: 'key',
    wsHost: 'localhost',
    wsPort: 8080,
    forceTls: false,
    authEndpoint,
});

// As the router tells the page. `only` names the props that the visit reloads.
function visit(event: 'start' | 'finish', method: string, only: string[] = [], path = '/posts') {
    const detail = {
        visit: { method, url: new URL(path, window.location.origin), only, completed: event === 'finish' },
    };
    document.dispatchEvent(new CustomEvent(`inertia:${event}`, { detail }));
}

// The event's channel feeds `props`. Answers whether Inertia goes on to reload them itself.
function broadcast(props: string[]) {
    const detail = {
        props,
        channel: { type: 'private', name: 'App.Models.User.1' },
        event: 'halogen.run',
        payload: {},
    };
    return document.dispatchEvent(new CustomEvent('inertia:live', { cancelable: true, detail }));
}

beforeAll(() => {
    stops = [trackVisits(), followSession({ show: vi.fn(), dismiss: vi.fn() })];
});

afterEach(() => vi.restoreAllMocks());

afterAll(() => stops.forEach((stop) => stop()));

describe('createRealtime', () => {
    // The first of these to connect.
    it('asks for no channel of a page whose session ended before it connected', async () => {
        const request = vi.fn().mockResolvedValue({ data: '{}' });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        visit('start', 'delete', [], '/admin/impersonation');
        await realtime.connect(broadcasting('/admin/forge/broadcasting/auth'));
        settings.authorize?.({ socketId: '1.2', channelName: 'private-halogen-user.3' }, vi.fn());
        await vi.waitFor(() => expect(request).toHaveBeenCalledOnce());
        expect(request.mock.calls[0][0].signal.aborted).toBe(true);

        visit('finish', 'delete', [], '/admin/impersonation');
        expect(memberSignal().aborted).toBe(false);
    });

    it("authorizes each channel at the route of the page shown, which follows a visit to another tenant's page", async () => {
        const request = vi.fn().mockResolvedValue({ data: '{"auth":"key:signature"}' });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        await realtime.connect(broadcasting('/admin/forge/broadcasting/auth'));
        const authorize = async (channelName: string) => {
            await new Promise((resolve) => settings.authorize?.({ socketId: '1.2', channelName }, resolve));
            return request.mock.lastCall?.[0].url;
        };

        expect(await authorize('private-halogen.admin.1.posts')).toBe('/admin/forge/broadcasting/auth');

        // Inertia announces the next page before it subscribes to that page's channels.
        const page = { props: { panel: { broadcasting: broadcasting('/admin/anvil/broadcasting/auth') } } };
        document.dispatchEvent(new CustomEvent('inertia:beforeUpdate', { detail: { page } }));
        expect(await authorize('private-halogen.admin.2.posts')).toBe('/admin/anvil/broadcasting/auth');

        // A partial reload's page carries no panel, and keeps the route.
        document.dispatchEvent(new CustomEvent('inertia:beforeUpdate', { detail: { page: { props: {} } } }));
        expect(await authorize('private-halogen.admin.2.posts.7')).toBe('/admin/anvil/broadcasting/auth');
    });

    it("opens one connection, and shows the notifications that the user's channel brings", async () => {
        const client = await realtime.connect(broadcasting('/auth'));
        expect(await realtime.connect(broadcasting('/auth'))).toBe(client);
        const detail = { props: [], event: NOTIFICATION, payload: { status: 'success', title: 'Exported' } };
        document.dispatchEvent(new CustomEvent('inertia:live', { cancelable: true, detail }));
        expect(notify).toHaveBeenCalledExactlyOnceWith({ status: 'success', title: 'Exported' });
    });

    it("authorizes a page's channels side by side, beside a save in flight", async () => {
        const answers: ((response: { data: string }) => void)[] = [];
        const request = vi.fn(() => new Promise((resolve) => answers.push(resolve)));
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        await realtime.connect(broadcasting('/admin/forge/broadcasting/auth'));
        visit('start', 'post');
        const authorized = ['private-posts', 'private-comments'].map(
            (channelName) => new Promise((resolve) => settings.authorize?.({ socketId: '1.2', channelName }, resolve)),
        );
        expect(request).toHaveBeenCalledTimes(2);
        answers.forEach((answer) => answer({ data: '{}' }));
        await expect(Promise.all(authorized)).resolves.toEqual([null, null]);
        visit('finish', 'post');
    });

    it.each([
        ['post', '/admin/logout'],
        ['location', '/admin/impersonation/3'],
        ['delete', '/admin/impersonation'],
    ])('cancels channel requests on %s %s and authorizes again on the next member page', async (method, path) => {
        const request = vi.fn().mockResolvedValue({ data: '{}' });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const panel = { broadcasting: broadcasting('/admin/forge/broadcasting/auth') };
        const pageOf = (id: string) => ({ detail: { page: { props: { panel, auth: { user: { id } } } } } });
        document.dispatchEvent(new CustomEvent('inertia:navigate', pageOf('3')));
        await realtime.connect(panel.broadcasting);
        const subscribe = () => settings.authorize?.({ socketId: '1.2', channelName: 'private-posts' }, vi.fn());
        subscribe();
        await vi.waitFor(() => expect(request).toHaveBeenCalledTimes(1));
        const signal = request.mock.calls[0][0].signal;
        expect(signal.aborted).toBe(false);
        if (method === 'location') {
            const detail = { url: new URL(path, location.href), versionChange: false };
            document.dispatchEvent(new CustomEvent('inertia:location', { detail }));
        } else {
            visit('start', method, [], path);
        }
        expect(signal.aborted).toBe(true);
        document.dispatchEvent(new CustomEvent('inertia:beforeUpdate', pageOf('3')));
        expect(memberSignal().aborted).toBe(true);
        document.dispatchEvent(new CustomEvent('inertia:beforeUpdate', pageOf('1')));
        subscribe();
        await vi.waitFor(() => expect(request).toHaveBeenCalledTimes(2));
        expect(request.mock.calls[1][0].signal.aborted).toBe(false);
        if (method !== 'location') visit('finish', method, [], path);
    });

    it('reloads what events feed during a write once the write lands, together', async () => {
        await realtime.connect(broadcasting('/auth'));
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
        await realtime.connect(broadcasting('/auth'));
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

describe("the socket's state", () => {
    const refresh = vi.fn();
    const move = (...states: string[]) => {
        for (let i = 1; i < states.length; i++) {
            settings.connection?.({ previous: states[i - 1], current: states[i] });
        }
    };

    beforeEach(async () => {
        await realtime.connect(broadcasting('/admin/broadcasting/auth'));
        vi.useFakeTimers();
        vi.spyOn(Math, 'random').mockReturnValue(0.5);
        refresh.mockClear();
        settings.onStatusChange?.(refresh);
    });

    afterEach(() => {
        vi.useRealTimers();
        setSocketLost(false);
    });

    it('refreshes nothing as the first connection opens', () => {
        move('initialized', 'connecting', 'connected');
        vi.runAllTimers();
        expect(refresh.mock.calls).toEqual([[true]]);
        expect(isSocketLost()).toBe(false);
    });

    it('is lost at once where nothing answers, whatever it tries next', () => {
        move('initialized', 'connecting', 'unavailable', 'connecting');
        vi.advanceTimersByTime(0);
        expect(isSocketLost()).toBe(true);
    });

    it('is lost and back at a moment of its own, and refreshes once', () => {
        move('connecting', 'connected', 'connecting', 'unavailable');
        expect(refresh).toHaveBeenLastCalledWith(false);
        vi.advanceTimersByTime(7000);
        expect(isSocketLost()).toBe(false);
        vi.advanceTimersByTime(500);
        expect(isSocketLost()).toBe(true);

        move('unavailable', 'connected');
        vi.advanceTimersByTime(7000);
        expect(isSocketLost()).toBe(true);
        expect(refresh).toHaveBeenLastCalledWith(false);
        vi.advanceTimersByTime(500);
        expect(isSocketLost()).toBe(false);
        expect(refresh.mock.calls).toEqual([[true], [false], [true]]);
    });

    it('starts no poll for a break shorter than that, whose changes it still fetches', () => {
        move('connecting', 'connected', 'connecting', 'connected');
        vi.advanceTimersByTime(7500);
        expect(isSocketLost()).toBe(false);
        expect(refresh.mock.calls).toEqual([[true], [false], [true]]);
    });
});
