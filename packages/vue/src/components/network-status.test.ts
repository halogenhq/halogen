// @vitest-environment jsdom
import { HttpNetworkError } from '@inertiajs/core';
import { router } from '@inertiajs/vue3';
import { screen } from '@testing-library/vue';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { cleanup, render } from '@/test/draw';
import { after } from '@/test/after';
import { toast } from '@/lib/toast';
import NetworkStatus from '@/components/network-status.vue';
import { english } from '@/test/catalog';

vi.mock('@/lib/toast', async (original) => ({
    ...(await original<typeof import('@/lib/toast')>()),
    toast: vi.fn(() => Promise.resolve()),
}));

// The toasts are worded in the messages of the page that the last visit showed.
beforeAll(() => {
    const page = { props: { panel: { locale: 'en', catalogUrl: english } } };
    document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page } }));
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    vi.mocked(toast).mockClear();
});

async function goOffline(offline: boolean) {
    vi.spyOn(navigator, 'onLine', 'get').mockReturnValue(!offline);
    await after(() => void window.dispatchEvent(new Event(offline ? 'offline' : 'online')));
}

const url = 'http://localhost:3000/admin/posts';

// Answers whether the visit's error event was cancelled.
function failedVisit(visit: Record<string, unknown>, meanwhile = () => {}) {
    const detail = { visit: { url: new URL(url), only: [], except: [], prefetch: false, async: false, ...visit } };
    document.dispatchEvent(new CustomEvent('inertia:start', { detail }));
    meanwhile();
    const error = new CustomEvent('inertia:networkError', {
        cancelable: true,
        detail: { error: new HttpNetworkError('Network error', url) },
    });
    document.dispatchEvent(error);
    document.dispatchEvent(new CustomEvent('inertia:finish', { detail }));
    return error.defaultPrevented;
}

describe('NetworkStatus', () => {
    it('shows the offline banner while the browser is offline', async () => {
        await render(() => h(NetworkStatus));
        expect(screen.getByRole('status').textContent).toBe('');
        await goOffline(true);
        expect(screen.getByRole('status').textContent).toContain("You're offline.");
        await goOffline(false);
        expect(screen.getByRole('status').textContent).toBe('');
    });

    it('toasts a failed visit with Retry, which visits again', async () => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        await render(() => h(NetworkStatus));
        expect(failedVisit({ method: 'get' }), 'the toast handles the error').toBe(true);
        const [notification] = vi.mocked(toast).mock.calls[0];
        expect(notification).toMatchObject({
            status: 'danger',
            title: expect.stringContaining("The page couldn't load."),
        });
        notification.button?.onClick();
        expect(visit).toHaveBeenCalledWith(new URL(url), expect.objectContaining({ only: [], except: [] }));
    });

    it('toasts a failed write without Retry', async () => {
        await render(() => h(NetworkStatus));
        expect(failedVisit({ method: 'post' })).toBe(true);
        expect(vi.mocked(toast).mock.calls[0][0]).toEqual({
            status: 'danger',
            title: "The server couldn't be reached, so nothing was saved",
        });
    });

    it('toasts a failed optimistic write, which Inertia sends as an async visit', async () => {
        await render(() => h(NetworkStatus));
        expect(failedVisit({ method: 'patch', async: true })).toBe(true);
        expect(toast).toHaveBeenCalledOnce();
    });

    it('toasts a failed write while a reload of the same address is in flight', async () => {
        await render(() => h(NetworkStatus));
        const reload = { url: new URL(url), method: 'get', async: true, prefetch: false };
        failedVisit({ method: 'patch' }, () =>
            document.dispatchEvent(new CustomEvent('inertia:start', { detail: { visit: reload } })),
        );
        expect(toast).toHaveBeenCalledOnce();
    });

    it('lets a background reload fail quietly, and leaves a prefetch to Inertia', async () => {
        await render(() => h(NetworkStatus));
        expect(failedVisit({ method: 'get', async: true })).toBe(true);
        expect(failedVisit({ method: 'get', prefetch: true })).toBe(false);
        expect(toast).not.toHaveBeenCalled();
    });
});
