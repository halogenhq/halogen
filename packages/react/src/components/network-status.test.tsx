// @vitest-environment jsdom
import { HttpNetworkError } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import { act, cleanup, render, screen } from '@testing-library/react';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import translations from '../../../../crates/halogen/resources/lang/en.json';
import { NetworkStatus } from '@/components/network-status';
import { toast } from '@/lib/toast';

vi.mock('@/lib/toast', async (original) => ({
    ...(await original<typeof import('@/lib/toast')>()),
    toast: vi.fn(() => Promise.resolve()),
}));

// The toasts are worded in the messages of the page that the last visit showed.
beforeAll(() => {
    const page = { props: { panel: { locale: 'en' }, translations } };
    document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { page } }));
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    vi.mocked(toast).mockClear();
});

function goOffline(offline: boolean) {
    vi.spyOn(navigator, 'onLine', 'get').mockReturnValue(!offline);
    act(() => void window.dispatchEvent(new Event(offline ? 'offline' : 'online')));
}

const url = 'http://localhost:3000/admin/posts';

/** A visit to `url` that the network fails, and whether its error event was cancelled. */
function failedVisit(visit: Record<string, unknown>) {
    const detail = { visit: { url: new URL(url), only: [], except: [], prefetch: false, async: false, ...visit } };
    document.dispatchEvent(new CustomEvent('inertia:start', { detail }));
    const error = new CustomEvent('inertia:networkError', {
        cancelable: true,
        detail: { error: new HttpNetworkError('Network error', url) },
    });
    document.dispatchEvent(error);
    document.dispatchEvent(new CustomEvent('inertia:finish', { detail }));
    return error.defaultPrevented;
}

describe('NetworkStatus', () => {
    it('shows the offline banner while the browser is offline', () => {
        render(<NetworkStatus />);
        expect(screen.getByRole('status').textContent).toBe('');
        goOffline(true);
        expect(screen.getByRole('status').textContent).toContain("You're offline.");
        goOffline(false);
        expect(screen.getByRole('status').textContent).toBe('');
    });

    it('toasts a failed visit with Retry, which visits again', () => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        render(<NetworkStatus />);
        expect(failedVisit({ method: 'get' }), 'the toast handles the error').toBe(true);
        const [notification] = vi.mocked(toast).mock.calls[0];
        expect(notification).toMatchObject({
            status: 'danger',
            title: expect.stringContaining("The page couldn't load."),
        });
        notification.button?.onClick();
        expect(visit).toHaveBeenCalledWith(new URL(url), expect.objectContaining({ only: [], except: [] }));
    });

    it('toasts a failed write without Retry', () => {
        render(<NetworkStatus />);
        expect(failedVisit({ method: 'post' })).toBe(true);
        expect(vi.mocked(toast).mock.calls[0][0]).toEqual({
            status: 'danger',
            title: "The server couldn't be reached, so nothing was saved.",
        });
    });

    it('lets a background reload fail quietly, and leaves a prefetch to Inertia', () => {
        render(<NetworkStatus />);
        expect(failedVisit({ method: 'get', async: true })).toBe(true);
        expect(failedVisit({ method: 'get', prefetch: true })).toBe(false);
        expect(toast).not.toHaveBeenCalled();
    });
});
