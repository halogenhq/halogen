// @vitest-environment jsdom
import { http, HttpNetworkError, HttpResponseError, router, type HttpRequestConfig } from '@inertiajs/core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Panel } from './contract.gen';
import { followIdle, getIdleState, goOn, logOut, stayLoggedIn, subscribeToIdleState } from './idle';
import * as ended from './session-ended';
import { followPage } from './toast';

const LIMIT = 900;
const client = http.getClient();
const leave = vi.spyOn(ended, 'leaveForLogin').mockImplementation(() => {});
const end = vi.spyOn(ended, 'endSession').mockImplementation(() => {});

// Another tab's end of the channel.
class Channel extends EventTarget {
    static open: Channel[] = [];
    sent: unknown[] = [];
    constructor() {
        super();
        Channel.open.push(this);
    }
    postMessage(message: unknown) {
        this.sent.push(message);
    }
    close() {}
}
const channel = () => Channel.open.at(-1)!;
const hear = (data: unknown) => channel().dispatchEvent(new MessageEvent('message', { data }));

let sent: string[];
// What the server knows: when the member was last active, in another tab too, and when their login ends, if ever.
let activeAt: number;
let endsAt: number | undefined;
let failure: Error | undefined;
let stops: (() => void)[];

const refusal = (status: number, body: object = {}, headers: Record<string, string> = {}) =>
    new HttpResponseError('', { status, data: JSON.stringify(body), headers });

async function answer({ method, url }: HttpRequestConfig) {
    sent.push(`${method} ${url}`);
    if (failure) throw failure;
    const left = Math.ceil(activeAt / 1000 + LIMIT - Date.now() / 1000);
    const loginLeft = endsAt === undefined ? undefined : Math.ceil((endsAt - Date.now()) / 1000);
    if (left <= 0 || (loginLeft ?? 1) <= 0) throw refusal(401, { reason: 'idle' });
    if (method === 'post') activeAt = Date.now();
    const status = { secondsLeft: left, loginSecondsLeft: loginLeft };
    return { status: 200, data: method === 'post' ? '' : JSON.stringify(status), headers: {} };
}

const navigate = (panel: Partial<Panel>) =>
    document.dispatchEvent(
        new CustomEvent('inertia:navigate', {
            detail: { page: { url: '/admin', props: { panel: { path: '/admin', locale: 'en', ...panel } } } },
        }),
    );
const pass = (seconds: number) => vi.advanceTimersByTimeAsync(seconds * 1000);
const type = () => window.dispatchEvent(new KeyboardEvent('keydown', { key: 'a' }));

beforeEach(() => {
    vi.useFakeTimers({ now: new Date('2026-12-27T09:00:00Z') });
    vi.stubGlobal('BroadcastChannel', Channel);
    http.setClient({ request: answer });
    sent = [];
    failure = undefined;
    activeAt = Date.now();
    endsAt = undefined;
    stops = [followPage()];
    navigate({ idleTimeout: LIMIT, reportsActivity: true });
    stops.push(followIdle());
});

afterEach(() => {
    for (const stop of stops.reverse()) stop();
    http.setClient(client);
    vi.unstubAllGlobals();
    vi.useRealTimers();
    vi.clearAllMocks();
});

describe('activity', () => {
    it('is told to the server at most once a minute, however long the member types', async () => {
        await pass(60);
        for (let second = 0; second < 120; second++) {
            type();
            await pass(1);
        }
        expect(sent).toEqual(['post /admin/idle', 'post /admin/idle', 'post /admin/idle']);
    });

    it('keeps a member who only types logged in', async () => {
        for (let minute = 0; minute < 40; minute++) {
            type();
            await pass(60);
        }
        expect(getIdleState()).toEqual({ phase: 'active' });
        expect(sent.every((request) => request.startsWith('post'))).toBe(true);
    });

    it('within a minute of a report counts at the end of it, and not by the end of the limit', async () => {
        await pass(60);
        type();
        await pass(30);
        type();
        await pass(30);
        expect(sent).toEqual(['post /admin/idle', 'post /admin/idle']);
        await pass(LIMIT - 60);
        expect(getIdleState()).toMatchObject({ phase: 'warning', secondsLeft: 60 });
    });

    it('waits for a visit, which counts itself', async () => {
        await pass(60);
        vi.spyOn(await import('./writes'), 'isVisiting').mockReturnValueOnce(true);
        type();
        expect(sent).toEqual([]);
        await pass(1);
        expect(sent).toEqual(['post /admin/idle']);
    });

    it('counts in a panel without a limit, which never warns', async () => {
        navigate({ reportsActivity: true });
        await pass(60);
        type();
        await pass(LIMIT * 2);
        expect(sent).toEqual(['post /admin/idle']);
        expect(getIdleState()).toEqual({ phase: 'active' });
        expect(leave).not.toHaveBeenCalled();
    });

    it('is no concern of a page for guests', async () => {
        navigate({});
        await pass(60);
        type();
        await pass(LIMIT * 2);
        expect(sent).toEqual([]);
    });
});

describe('the warning', () => {
    it('counts the last minute down, which activity alone does not stop', async () => {
        await pass(LIMIT - 61);
        expect(getIdleState()).toEqual({ phase: 'active' });
        await pass(1);
        expect(getIdleState()).toEqual({ phase: 'warning', secondsLeft: 60, unsaved: false, endsAnyway: false });
        type();
        await pass(10);
        expect(getIdleState()).toMatchObject({ phase: 'warning', secondsLeft: 50 });
        expect(sent).toEqual(['get /admin/idle']);
    });

    it('takes the time from the server, whose clock started before the page', async () => {
        activeAt -= 5000;
        await pass(LIMIT - 60);
        expect(getIdleState()).toMatchObject({ phase: 'warning', secondsLeft: 55 });
    });

    it('tells of a form that would lose its changes', async () => {
        const release = ended.holdUnsavedForm();
        await pass(LIMIT - 60);
        expect(getIdleState()).toMatchObject({ unsaved: true });
        release();
    });

    it('ends when the member stays, in the other tabs too', async () => {
        await pass(LIMIT - 30);
        stayLoggedIn();
        await pass(0);
        expect(getIdleState()).toEqual({ phase: 'active' });
        expect(channel().sent).toEqual([{ type: 'active', at: Date.now() }]);
        await pass(LIMIT - 61);
        expect(getIdleState()).toEqual({ phase: 'active' });
    });

    it('stays away while the member works in another tab or panel', async () => {
        await pass(600);
        activeAt = Date.now();
        await pass(LIMIT - 600);
        expect(getIdleState()).toEqual({ phase: 'active' });
        expect(sent).toEqual(['get /admin/idle']);
    });

    it('closes as another tab answers it', async () => {
        await pass(LIMIT - 30);
        activeAt = Date.now();
        hear({ type: 'active', at: Date.now() });
        expect(getIdleState()).toEqual({ phase: 'active' });
    });

    it('still comes without a network', async () => {
        failure = new HttpNetworkError('offline');
        await pass(LIMIT - 60);
        expect(getIdleState()).toMatchObject({ phase: 'warning', secondsLeft: 60 });
    });

    it('logs out through the panel', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        await pass(LIMIT - 30);
        logOut();
        expect(post).toHaveBeenCalledExactlyOnceWith('/admin/logout', {}, expect.anything());
    });
});

describe('a login that lasts for so long at most', () => {
    const SPAN = 1200;
    const limits = { idleTimeout: LIMIT, reportsActivity: true, loginSecondsLeft: SPAN };
    const work = async (seconds: number) => {
        for (let second = 0; second < seconds; second += 30) {
            type();
            await pass(30);
        }
    };
    beforeEach(() => {
        endsAt = Date.now() + SPAN * 1000;
        navigate(limits);
    });

    it('warns a minute before its end, however active the member is', async () => {
        await work(SPAN - 90);
        expect(getIdleState()).toEqual({ phase: 'active' });
        await work(30);
        await pass(0);
        expect(getIdleState()).toEqual({ phase: 'warning', secondsLeft: 60, unsaved: false, endsAnyway: true });
    });

    it('leaves the last minute to the member who read the warning, and then ends', async () => {
        await work(SPAN - 60);
        goOn();
        expect(getIdleState()).toEqual({ phase: 'active' });
        await work(30);
        expect(getIdleState()).toEqual({ phase: 'active' });
        expect(leave).not.toHaveBeenCalled();
        await pass(31);
        expect(leave).toHaveBeenCalled();
    });

    it('asks first whether an idle member is there', async () => {
        await pass(LIMIT - 60);
        expect(getIdleState()).toMatchObject({ phase: 'warning', endsAnyway: false });
    });

    it('counts from the first page that told, which one from the history does not move', async () => {
        await work(600);
        navigate(limits);
        await work(SPAN - 660);
        await pass(0);
        expect(getIdleState()).toMatchObject({ phase: 'warning', endsAnyway: true });
    });

    it('goes on after another login in this browser', async () => {
        await work(600);
        endsAt = Date.now() + SPAN * 1000;
        await work(SPAN - 660);
        await pass(0);
        expect(getIdleState()).toEqual({ phase: 'active' });
    });

    it('ends in a panel where nothing counts as an activity', async () => {
        navigate({ loginSecondsLeft: SPAN });
        activeAt += SPAN * 1000;
        await work(SPAN - 60);
        await pass(0);
        expect(sent).toEqual(['get /admin/idle']);
        expect(getIdleState()).toMatchObject({ phase: 'warning', endsAnyway: true });
    });
});

describe('the end', () => {
    it('covers the page and leaves for the login, with the other tabs', async () => {
        const states: string[] = [];
        stops.push(subscribeToIdleState(() => states.push(getIdleState().phase)));
        await pass(LIMIT);
        expect(states.at(-1)).toBe('checking');
        expect(leave).toHaveBeenCalled();
        expect(channel().sent).toEqual([{ type: 'ended' }]);
    });

    it('shows nothing of the page until the server can be reached', async () => {
        failure = new HttpNetworkError('offline');
        await pass(LIMIT + 120);
        expect(getIdleState()).toEqual({ phase: 'checking' });
        expect(leave).not.toHaveBeenCalled();
        failure = undefined;
        await pass(5);
        expect(leave).toHaveBeenCalled();
    });

    it('comes with the logout of another tab', () => {
        hear({ type: 'ended' });
        expect(leave).toHaveBeenCalledOnce();
    });

    it('leaves a panel without a limit to its next request', async () => {
        navigate({ reportsActivity: true });
        hear({ type: 'ended' });
        expect(leave).not.toHaveBeenCalled();
        await pass(60);
        failure = refusal(401);
        type();
        await pass(0);
        expect(leave).not.toHaveBeenCalled();
        expect(end).toHaveBeenCalledOnce();
    });

    it('leaves the page of a login that ended before its limit, whose form may hold changes, until the time is up', async () => {
        await pass(60);
        failure = refusal(401);
        type();
        await pass(0);
        expect(end).toHaveBeenCalledExactlyOnceWith(failure, false);
        await pass(LIMIT - 60);
        expect(getIdleState()).toMatchObject({ phase: 'warning', secondsLeft: 60 });
        expect(leave).not.toHaveBeenCalled();

        stayLoggedIn();
        await pass(0);
        expect(getIdleState()).toEqual({ phase: 'active' });
        expect(end).toHaveBeenLastCalledWith(failure, true);
        await pass(LIMIT);
        expect(leave).toHaveBeenCalled();
    });

    it('comes with the refusal of a user, and not with that of a stale CSRF token', async () => {
        await pass(60);
        failure = refusal(403, {}, { 'x-csrf-error': 'token-mismatch' });
        type();
        await pass(0);
        expect(getIdleState()).toEqual({ phase: 'active' });
        expect(leave).not.toHaveBeenCalled();

        failure = refusal(403);
        await pass(60);
        expect(leave).toHaveBeenCalled();
    });

    const logout = (event: 'start' | 'finish') => {
        const visit = { method: 'post', url: new URL('http://localhost/admin/logout'), completed: event === 'finish' };
        document.dispatchEvent(new CustomEvent(`inertia:${event}`, { detail: { visit } }));
    };

    it('is told to the other tabs as the login page takes the place of the panel', () => {
        const { sent: told } = channel();
        logout('start');
        expect(told).toEqual([]);
        stops.pop()?.();
        expect(told).toEqual([{ type: 'ended' }]);
    });

    it('is told to nobody after a logout that failed', () => {
        const { sent: told } = channel();
        logout('start');
        logout('finish');
        stops.pop()?.();
        expect(told).toEqual([]);
    });
});

describe('a page that slept', () => {
    // The clock went on without the page's timers.
    const sleep = (seconds: number) => vi.setSystemTime(Date.now() + seconds * 1000);

    it('is covered as it wakes, before the server answers', async () => {
        sleep(600);
        document.dispatchEvent(new Event('visibilitychange'));
        expect(getIdleState()).toEqual({ phase: 'checking' });
        await pass(0);
        expect(getIdleState()).toEqual({ phase: 'active' });
        expect(sent).toEqual(['get /admin/idle']);
    });

    it('counts nothing that the member did before', async () => {
        type();
        sleep(600);
        await pass(120);
        expect(sent).toEqual(['get /admin/idle']);
    });

    it('leaves when the limit passed meanwhile', async () => {
        sleep(LIMIT * 4);
        await pass(1);
        expect(getIdleState()).toEqual({ phase: 'checking' });
        expect(leave).toHaveBeenCalled();
    });

    it('is covered as the browser brings it back from its history', () => {
        window.dispatchEvent(new PageTransitionEvent('pageshow', { persisted: true }));
        expect(getIdleState()).toEqual({ phase: 'checking' });
    });

    it('is not a tab in the background, whose timer runs once a minute', async () => {
        sleep(59);
        await pass(1);
        expect(getIdleState()).toEqual({ phase: 'active' });
        expect(sent).toEqual([]);
    });

    it('shows again where the panel has no limit', async () => {
        failure = refusal(404);
        sleep(600);
        await pass(1);
        expect(getIdleState()).toEqual({ phase: 'active' });
    });
});
