// @vitest-environment jsdom
import { HttpResponseError, router } from '@inertiajs/core';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { endSession, followSession, holdUnsavedForm } from './session-ended';
import { followPage } from './toast';
import { trackVisits } from './writes';

const show = vi.fn();
const dismiss = vi.fn();
const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
const forms: (() => void)[] = [];
let stops: (() => void)[] = [];

function fire(name: string, detail: object): Event {
    const event = new CustomEvent(`inertia:${name}`, { detail, cancelable: true });
    document.dispatchEvent(event);
    return event;
}

const refuse = (status = 401, headers: Record<string, string> = {}) =>
    fire('httpException', { response: { status, data: { message: 'Unauthenticated.' }, headers } });

const write = (name: 'start' | 'finish') => fire(name, { visit: { method: 'patch', async: false } });

beforeAll(() => {
    stops = [trackVisits(), followPage()];
    fire('navigate', { page: { props: { panel: { path: '/admin/forge' } } } });
});

beforeEach(() => {
    stops.push(followSession({ show, dismiss }));
});

afterEach(() => {
    stops.pop()?.();
    for (const release of forms.splice(0)) release();
    vi.clearAllMocks();
});

afterAll(() => {
    for (const stop of stops) stop();
});

describe('an ended session', () => {
    it('leads a page without an unsaved form to the login, through its own URL', () => {
        expect(refuse().defaultPrevented).toBe(true);
        expect(visit).toHaveBeenCalledExactlyOnceWith(window.location.href, { replace: true });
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
        const replace = vi.fn();
        vi.stubGlobal('location', { ...window.location, replace });
        forms.push(holdUnsavedForm());
        const response = { status: 401, data: JSON.stringify({ reason: 'idle' }), headers: {} };
        expect(fire('httpException', { response }).defaultPrevented).toBe(true);
        endSession(new HttpResponseError('', response));
        endSession({ reason: 'idle' });
        expect(replace).toHaveBeenCalledExactlyOnceWith('/admin/forge');
        expect(show).not.toHaveBeenCalled();
        vi.unstubAllGlobals();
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
