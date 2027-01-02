// @vitest-environment jsdom
import { HttpResponseError, router } from '@inertiajs/core';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { endSession, followSession, holdUnsavedForm } from './session-ended';
import { followPage } from './toast';
import { trackVisits } from './writes';

const show = vi.fn();
const dismiss = vi.fn();
const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
const reload = vi.fn();
const assign = vi.fn();
const replace = vi.fn();
const forms: (() => void)[] = [];
let stops: (() => void)[] = [];

function fire(name: string, detail: object): Event {
    const event = new CustomEvent(`inertia:${name}`, { detail, cancelable: true });
    document.dispatchEvent(event);
    return event;
}

const refuse = (status = 401, headers: Record<string, string> = {}) =>
    fire('httpException', { response: { status, data: { message: 'Unauthenticated.' }, headers } });

const challenge = () => refuse(403, { 'cf-mitigated': 'challenge' });

const write = (name: 'start' | 'finish') => fire(name, { visit: { method: 'patch', async: false } });

// A click on a link to another page.
const open = (path: string) =>
    fire('start', {
        visit: { id: path, method: 'get', url: new URL(path, location.href), only: [], except: [], reset: [] },
    });

const login = expect.objectContaining({ url: '/admin/forge', openUrlInNewTab: true });

beforeAll(() => {
    stops = [trackVisits(), followPage()];
    fire('navigate', { page: { props: { panel: { path: '/admin/forge' } } } });
});

beforeEach(() => {
    vi.stubGlobal('location', { href: window.location.href, reload, assign, replace });
    stops.push(followSession({ show, dismiss }));
});

afterEach(() => {
    stops.pop()?.();
    for (const release of forms.splice(0)) release();
    vi.clearAllMocks();
    vi.unstubAllGlobals();
    sessionStorage.clear();
    // Back to a page that the browser kept as it left it.
    window.dispatchEvent(new Event('pageshow'));
});

afterAll(() => {
    for (const stop of stops) stop();
});

describe('an ended session', () => {
    it('leads a page without an unsaved form to the login, through its own URL', () => {
        expect(refuse().defaultPrevented).toBe(true);
        expect(visit).toHaveBeenCalledExactlyOnceWith(window.location.href, expect.objectContaining({ replace: true }));
        expect(reload).not.toHaveBeenCalled();
        expect(show).not.toHaveBeenCalled();
    });

    it('keeps a page with an unsaved form, and leads to the login in a new tab', () => {
        forms.push(holdUnsavedForm());
        expect(refuse().defaultPrevented).toBe(true);
        expect(visit).not.toHaveBeenCalled();
        expect(show).toHaveBeenCalledExactlyOnceWith(
            expect.objectContaining({
                status: 'danger',
                duration: 'persistent',
                actions: [expect.objectContaining({ url: '/admin/forge', openUrlInNewTab: true })],
            }),
        );
    });

    it('is told once by the polls, and again by what the user does', async () => {
        forms.push(holdUnsavedForm());
        refuse();
        refuse();
        expect(show).toHaveBeenCalledTimes(1);

        write('start');
        refuse();
        write('finish');
        await Promise.resolve();
        expect(show).toHaveBeenCalledTimes(2);
        endSession();
        expect(show).toHaveBeenCalledTimes(3);
        expect(new Set(show.mock.calls.map(([toast]) => (toast as { id: string }).id)).size).toBe(1);
    });

    it('waits for the write in flight, whose page shows that the user is logged in', async () => {
        write('start');
        expect(refuse().defaultPrevented).toBe(true);
        fire('success', {});
        write('finish');
        await Promise.resolve();
        expect(visit).not.toHaveBeenCalled();

        write('start');
        refuse();
        expect(visit).not.toHaveBeenCalled();
        write('finish');
        await Promise.resolve();
        expect(visit).toHaveBeenCalledOnce();
    });

    it('is over once a visit goes through, whose toast goes', () => {
        fire('success', {});
        expect(dismiss).not.toHaveBeenCalled();

        forms.push(holdUnsavedForm());
        refuse();
        fire('success', {});
        expect(dismiss).toHaveBeenCalledExactlyOnceWith((show.mock.calls[0][0] as { id: string }).id);
        refuse();
        expect(show).toHaveBeenCalledTimes(2);
    });

    it('leads to the login once the last unsaved form is saved or gone', () => {
        const [first, second] = [holdUnsavedForm(), holdUnsavedForm()];
        first();
        refuse();
        expect(visit).not.toHaveBeenCalled();
        second();
        refuse();
        expect(visit).toHaveBeenCalledOnce();
    });

    it("leaves for the panel's login once its limit ended the login, unsaved form or not", () => {
        forms.push(holdUnsavedForm());
        const response = { status: 401, data: JSON.stringify({ reason: 'idle' }), headers: {} };
        expect(fire('httpException', { response }).defaultPrevented).toBe(true);
        endSession(new HttpResponseError('', response));
        endSession({ reason: 'idle' });
        expect(replace).toHaveBeenCalledExactlyOnceWith('/admin/forge');
        expect(show).not.toHaveBeenCalled();
    });

    it("leaves every other refusal, and a page of the application's own, to the renderer", () => {
        expect(refuse(403).defaultPrevented).toBe(false);
        expect(refuse(401, { 'x-inertia': 'true' }).defaultPrevented).toBe(false);
        expect(visit).not.toHaveBeenCalled();
    });

    it('is followed once however often the renderer asks', () => {
        expect(followSession({ show, dismiss })).toBe(stops[2]);
        forms.push(holdUnsavedForm());
        refuse();
        expect(show).toHaveBeenCalledOnce();
    });
});

// The panel leads a visit to its login, so one that gets a `401` met a proxy such as Cloudflare Access.
describe('a proxy that asks for its own login', () => {
    const answerVisit = (response: object) => visit.mock.lastCall![1]!.onHttpException!(response as never);
    const refusal = { status: 401, data: '<html>', headers: {} };

    it('loads the page with the browser, which the proxy leads to its login', () => {
        refuse();
        expect(answerVisit(refusal)).toBe(false);
        expect(reload).toHaveBeenCalledOnce();
        expect(show).not.toHaveBeenCalled();
    });

    it('loads the page that the user was opening', () => {
        open('/admin/comments');
        refuse();
        expect(visit.mock.lastCall![0]).toBe(new URL('/admin/comments', window.location.href).href);
        answerVisit(refusal);
        expect(assign).toHaveBeenCalledExactlyOnceWith(new URL('/admin/comments', window.location.href).href);
        fire('finish', { visit: { id: '/admin/comments' } });
    });

    it('loads it once, and says so where the requests are still refused', () => {
        refuse();
        answerVisit(refusal);
        refuse();
        expect(visit, 'the page that is on its way out asks for nothing').toHaveBeenCalledOnce();

        window.dispatchEvent(new Event('pageshow'));
        refuse();
        answerVisit(refusal);
        expect(reload).toHaveBeenCalledOnce();
        expect(show).toHaveBeenCalledExactlyOnceWith(expect.objectContaining({ actions: [login] }));

        fire('success', {});
        refuse();
        answerVisit(refusal);
        expect(reload).toHaveBeenCalledTimes(2);
    });

    it('keeps a form that the user fills in meanwhile', () => {
        refuse();
        forms.push(holdUnsavedForm());
        answerVisit(refusal);
        expect(reload).not.toHaveBeenCalled();
        expect(show).toHaveBeenCalledOnce();
    });

    it('leaves the error page of the visit to the renderer', () => {
        refuse();
        expect(answerVisit({ status: 403, data: {}, headers: { 'x-inertia': 'true' } })).toBeUndefined();
        expect(reload).not.toHaveBeenCalled();
    });

    it('says so where the browser keeps no record of the load', () => {
        vi.spyOn(Storage.prototype, 'getItem').mockImplementationOnce(() => {
            throw new DOMException('Denied', 'SecurityError');
        });
        challenge();
        expect(reload).not.toHaveBeenCalled();
        expect(show).toHaveBeenCalledOnce();
    });
});

describe("Cloudflare's challenge", () => {
    it('loads the page with the browser, which can solve it', () => {
        expect(challenge().defaultPrevented).toBe(true);
        expect(reload).toHaveBeenCalledOnce();
        expect(visit).not.toHaveBeenCalled();
    });

    it('loads the page that the user was opening', () => {
        open('/admin/comments');
        challenge();
        expect(assign).toHaveBeenCalledExactlyOnceWith(new URL('/admin/comments', window.location.href).href);
        fire('finish', { visit: { id: '/admin/comments' } });
    });

    it('keeps an unsaved form, and leads to the panel in a new tab', () => {
        forms.push(holdUnsavedForm());
        expect(challenge().defaultPrevented).toBe(true);
        expect(reload).not.toHaveBeenCalled();
        expect(show).toHaveBeenCalledExactlyOnceWith(
            expect.objectContaining({ duration: 'persistent', actions: [login] }),
        );
    });
});
