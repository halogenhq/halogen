// @vitest-environment jsdom
import { router } from '@inertiajs/core';
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import {
    describeUpdate,
    followVersion,
    isLeavingForUpdate,
    isPanelUpdated,
    subscribeToPanelUpdate,
} from './panel-update';
import { holdUnsavedForm } from './session-ended';
import { followPage } from './toast';
import { trackVisits } from './writes';

const show = vi.fn();
const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
const forms: (() => void)[] = [];
let stops: (() => void)[] = [];

function fire(name: string, detail: object): Event {
    const event = new CustomEvent(`inertia:${name}`, { detail, cancelable: true });
    document.dispatchEvent(event);
    return event;
}

// The answer of a server that runs another version, or an external address without `versionChange`. Whether the browser
// goes there.
const answer = (path = window.location.pathname, versionChange = true) =>
    !fire('location', { url: new URL(path, window.location.href), versionChange }).defaultPrevented;

function during<T>(visit: object, run: () => T): T {
    const detail = { visit: { method: 'get', async: false, ...visit } };
    fire('start', detail);
    try {
        return run();
    } finally {
        fire('finish', detail);
    }
}

beforeAll(() => {
    stops = [trackVisits(), followPage()];
});

beforeEach(() => {
    stops.push(followVersion(show));
});

afterEach(() => {
    stops.pop()?.();
    for (const release of forms.splice(0)) release();
    vi.clearAllMocks();
});

afterAll(() => {
    for (const stop of stops) stop();
});

const failPart = async () => {
    window.dispatchEvent(new Event('vite:preloadError', { cancelable: true }));
    await Promise.resolve();
};

describe('a panel that the server has updated', () => {
    it('asks for the version once Inertia has a page and a part fails to load, one request at a time', async () => {
        await failPart();
        expect(reload).not.toHaveBeenCalled();
        fire('navigate', { page: { props: { panel: { path: '/admin/forge' } } } });
        await failPart();
        await failPart();
        expect(reload).toHaveBeenCalledExactlyOnceWith(
            expect.objectContaining({ only: ['errors'], preserveErrors: true }),
        );
        reload.mock.calls[0][0]!.onFinish!({} as never);
        await failPart();
        expect(reload).toHaveBeenCalledTimes(2);
        expect(isPanelUpdated(), 'the network failed the part').toBe(false);
    });

    it('tells it once, and leaves the page to the user', async () => {
        const changed = vi.fn();
        const unsubscribe = subscribeToPanelUpdate(changed);
        expect([answer(), answer()]).toEqual([false, false]);
        expect(isPanelUpdated()).toBe(true);
        expect(changed).toHaveBeenCalledOnce();
        expect(show).toHaveBeenCalledExactlyOnceWith(
            expect.objectContaining({
                title: 'errors.updated',
                body: 'errors.descriptions.updated',
                duration: 'persistent',
            }),
        );
        await failPart();
        expect(reload).not.toHaveBeenCalled();
        unsubscribe();
    });

    it('says to save first while a form holds changes', () => {
        const t = (key: string) => key;
        expect(describeUpdate(t)).toBe('errors.descriptions.updated');
        forms.push(holdUnsavedForm());
        expect(describeUpdate(t)).toBe('errors.descriptions.updated_unsaved');
    });

    it("lets a user's visit load the page anew, but not under a form that isn't saved", () => {
        expect(during({}, answer)).toBe(true);
        expect(show).not.toHaveBeenCalled();
        forms.push(holdUnsavedForm());
        expect(during({}, () => answer('/admin/forge/tags'))).toBe(true);
        expect(during({}, answer)).toBe(false);
        expect(show).toHaveBeenCalledOnce();
    });

    it('loads what a save redirects to, with nothing left to ask on another page', () => {
        forms.push(holdUnsavedForm());
        expect(during({ method: 'patch' }, answer)).toBe(true);
        expect(isLeavingForUpdate(), 'the save may have been refused').toBe(false);
        expect(during({ method: 'post' }, () => answer('/admin/forge/posts/7/edit'))).toBe(true);
        expect(isLeavingForUpdate()).toBe(true);
    });

    it('leaves an external address alone', () => {
        expect(answer('/exports/7', false)).toBe(true);
        expect(isPanelUpdated()).toBe(false);
    });
});
