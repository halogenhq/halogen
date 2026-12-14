// @vitest-environment jsdom
import { http, router } from '@inertiajs/core';
import { describe, expect, it, vi } from 'vitest';

function fire(name: string, detail: object) {
    document.dispatchEvent(new CustomEvent(`inertia:${name}`, { detail }));
}

describe('@halogenhq/core', () => {
    it('registers no listener as it loads', async () => {
        const listeners = [
            vi.spyOn(router, 'on'),
            vi.spyOn(http, 'onRequest'),
            vi.spyOn(http, 'onResponse'),
            vi.spyOn(http, 'onError'),
            vi.spyOn(document, 'addEventListener'),
        ];
        await import('./index');
        await import('./table');
        for (const listener of listeners) expect(listener).not.toHaveBeenCalled();
        vi.restoreAllMocks();
    });

    it('counts the requests from trackRequests until its stop, once however often it runs', async () => {
        const { isRequesting, isWriting, trackRequests } = await import('./index');
        const stop = trackRequests();
        expect(trackRequests()).toBe(stop);
        fire('start', { visit: { method: 'post' } });
        expect(isWriting()).toBe(true);
        fire('finish', { visit: { method: 'post' } });
        expect(isRequesting()).toBe(false);

        stop();
        fire('start', { visit: { method: 'post' } });
        expect(isWriting()).toBe(false);
        expect(trackRequests()).not.toBe(stop);
    });

    it("follows the page's props from followPage until its stop, once however often it runs", async () => {
        const { followPage } = await import('./index');
        const { toastPanelPath } = await import('./toast');
        const stop = followPage();
        expect(followPage()).toBe(stop);
        fire('navigate', { page: { props: { panel: { path: '/admin' } } } });
        expect(toastPanelPath()).toBe('/admin');

        stop();
        fire('navigate', { page: { props: { panel: { path: '/write' } } } });
        expect(toastPanelPath()).toBe('/admin');
    });
});
