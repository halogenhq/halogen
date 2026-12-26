// @vitest-environment jsdom
import { coverWindowBottom } from '@halogenhq/core';
import { settle } from '@ui-sdk/core/testing';
import { usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeAll, describe, expect, it, vi } from 'vitest';
import { dismissToast, toast } from '@/lib/toast';
import { Toaster, toaster } from '@/components/toaster';
import { english } from '@/test/catalog';

beforeAll(() => {
    // The `Toaster` renders beside the page and reads the panel's messages from the visit that showed it.
    document.dispatchEvent(
        new CustomEvent('inertia:navigate', {
            detail: { page: { props: { panel: { locale: 'en', catalogUrl: english } } } },
        }),
    );
});

afterEach(async () => {
    await act(async () => {
        toaster.dismiss();
        await settle();
    });
    cleanup();
});

// Shows `notification` as `toast()` does, and waits for the region to show it.
async function show(notification: Parameters<typeof toast>[0]) {
    await act(async () => {
        await toast(notification);
        await settle();
    });
}

describe('Toaster', () => {
    it("drops a phone's toasts from the top while a sheet or a drawer covers the window's bottom", async () => {
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        render(<Toaster />);
        await show({ status: 'success', title: 'Undone' });
        const region = screen.getByRole('region', { name: 'Notifications' });
        expect(region.getAttribute('data-side')).toBe('bottom');
        let uncover = () => {};
        act(() => {
            uncover = coverWindowBottom();
        });
        expect(region.getAttribute('data-side')).toBe('top');
        act(uncover);
        expect(region.getAttribute('data-side')).toBe('bottom');
        vi.restoreAllMocks();
    });

    it('shows a toast queued before it mounted, in a region named in the panel’s language', async () => {
        await act(async () => {
            await toast({ status: 'success', title: 'Post saved' });
        });
        expect(screen.queryByRole('region')).toBeNull();

        render(<Toaster />);
        await act(settle);
        const region = screen.getByRole('region', { name: 'Notifications' });
        expect(region.getAttribute('aria-keyshortcuts')).toBe('F6');
        expect(within(region).getByText('Post saved')).toBeTruthy();
    });

    it("renders its toasts' buttons beside the page, outside Inertia's context", async () => {
        vi.mocked(usePage).mockImplementation(() => {
            throw new Error('usePage must be used within the Inertia component');
        });
        try {
            render(<Toaster />);
            await show({
                status: 'success',
                title: 'Published',
                actions: [{ name: 'view', label: 'View post', url: '/admin/posts/1', requiresConfirmation: false }],
                button: { label: 'Try again', onClick: () => {} },
            });
            expect(screen.getByRole('link', { name: 'View post' })).toBeTruthy();
            expect(screen.getByRole('button', { name: 'Try again' })).toBeTruthy();
            expect(screen.getByRole('button', { name: 'Close' })).toBeTruthy();
        } finally {
            vi.mocked(usePage).mockReset();
        }
    });

    it("puts the notification's actions and the renderer's button in one row under the body", async () => {
        render(<Toaster />);
        await show({
            status: 'warning',
            title: 'Not saved',
            body: 'The network is down.',
            actions: [{ name: 'view', label: 'View post', url: '/admin/posts/1', requiresConfirmation: false }],
            button: { label: 'Try again', onClick: () => {} },
        });
        const retry = screen.getByRole('button', { name: 'Try again' });
        const row = retry.parentElement as HTMLElement;
        expect([...row.children].map((child) => child.textContent)).toEqual(['View post', 'Try again']);
        expect(screen.getByText('The network is down.').nextElementSibling).toBe(row);
        // The close button keeps its own place at the toast's end, centred on the title's line.
        const close = screen.getByRole('button', { name: 'Close' });
        expect(row.contains(close)).toBe(false);
        expect(close.classList).toContain('-my-1');
    });

    it('shows a toast with the id of one that still shows in its place, and dismisses it by that id', async () => {
        render(<Toaster />);
        await show({ id: 'sync', status: 'danger', title: 'Not synced', duration: 'persistent' });
        await show({ id: 'sync', status: 'danger', title: 'Still not synced', duration: 'persistent' });
        expect(screen.queryByText('Not synced')).toBeNull();
        expect(screen.getByText('Still not synced')).toBeTruthy();

        await act(async () => {
            await dismissToast('sync');
            await settle();
        });
        await waitFor(() => expect(screen.queryByText('Still not synced')).toBeNull());
    });

    it('announces a danger toast assertively and any other politely, once each', async () => {
        render(<Toaster />);
        // What each of UI SDK's shared live regions says, as it changes.
        const heard: string[] = [];
        const said = new Map<Element, string>();
        const observer = new MutationObserver(() => {
            for (const region of document.querySelectorAll('[data-ui-sdk-announcer]')) {
                const text = region.textContent ?? '';
                if (text && said.get(region) !== text) heard.push(`${region.getAttribute('aria-live')}: ${text}`);
                said.set(region, text);
            }
        });
        observer.observe(document.body, { subtree: true, childList: true, characterData: true });
        try {
            await show({ status: 'danger', title: 'Not saved', body: 'The post has changed. Reload and try again.' });
            await show({ status: 'success', title: 'Post saved' });
            await waitFor(() =>
                expect(heard).toEqual([
                    'assertive: Not saved. The post has changed. Reload and try again.',
                    'polite: Post saved',
                ]),
            );
        } finally {
            observer.disconnect();
        }
    });

    it('closes a toast by its Close button, and runs and closes the button the renderer put on it', async () => {
        const retry = vi.fn();
        render(<Toaster />);
        await show({ status: 'warning', title: 'Offline', button: { label: 'Try again', onClick: retry } });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Try again' }));
            await settle();
        });
        expect(retry).toHaveBeenCalledTimes(1);
        expect(screen.queryByText('Offline')).toBeNull();

        await show({ status: 'success', title: 'Published' });
        await act(async () => {
            fireEvent.click(screen.getByRole('button', { name: 'Close' }));
            await settle();
        });
        expect(screen.queryByText('Published')).toBeNull();
    });

    it('keeps a persistent toast until the user closes it, and closes another after its duration', async () => {
        vi.useFakeTimers();
        try {
            render(<Toaster />);
            await act(async () => {
                await toast({ status: 'info', title: 'Import running', duration: 'persistent' });
                await toast({ status: 'info', title: 'Copied', duration: 2000 });
                await vi.advanceTimersByTimeAsync(100);
            });
            expect(screen.getByText('Copied')).toBeTruthy();
            await act(async () => {
                await vi.advanceTimersByTimeAsync(60_000);
            });
            expect(screen.queryByText('Copied')).toBeNull();
            expect(screen.getByText('Import running')).toBeTruthy();
        } finally {
            if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
            vi.useRealTimers();
        }
    });

    it('keeps a danger toast until the user closes it, and shows a repeated one once', async () => {
        vi.useFakeTimers();
        try {
            render(<Toaster />);
            await act(async () => {
                await toast({ status: 'danger', title: 'Not saved' });
                await toast({ status: 'danger', title: 'Not saved' });
                await toast({ status: 'danger', title: 'Not saved', body: 'The post is locked.' });
                await toast({ status: 'danger', title: 'Too many tries', duration: 2000 });
                await vi.advanceTimersByTimeAsync(60_000);
            });
            expect(screen.getAllByText('Not saved')).toHaveLength(2);
            expect(screen.queryByText('Too many tries'), 'a set duration wins').toBeNull();
        } finally {
            if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
            vi.useRealTimers();
        }
    });
});
