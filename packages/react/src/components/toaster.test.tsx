// @vitest-environment jsdom
import { coverWindowBottom } from '@halogenhq/core';
import { settle } from '@ui-sdk/core/testing';
import { http } from '@inertiajs/core';
import { router, usePage } from '@inertiajs/react';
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

    it('names each toast by its title and describes it by its body, with its status as its type', async () => {
        render(<Toaster />);
        await show({ status: 'danger', title: 'Not saved', body: 'The post has changed. Reload and try again.' });
        const item = screen.getByText('Not saved').closest('[data-slot="toast"]') as HTMLElement;
        expect(item.getAttribute('data-type')).toBe('error');
        expect(document.getElementById(item.getAttribute('aria-labelledby')!)?.textContent).toBe('Not saved');
        expect(document.getElementById(item.getAttribute('aria-describedby')!)?.textContent).toBe(
            'The post has changed. Reload and try again.',
        );
        expect(item.querySelector('[data-slot="toast-icon"]')?.className).toContain('color-danger');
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

    it('moves the focus to the newest toast with F6 and back, and closes the focused one with Escape', async () => {
        render(
            <>
                <button>Save</button>
                <Toaster />
            </>,
        );
        await show({ status: 'info', title: 'Older' });
        await show({ status: 'info', title: 'Newer' });
        const save = screen.getByRole('button', { name: 'Save' });
        act(() => save.focus());

        await act(async () => {
            fireEvent.keyDown(save, { key: 'F6', code: 'F6' });
            await settle();
        });
        const newer = screen.getByText('Newer').closest('[data-slot="toast"]') as HTMLElement;
        expect(document.activeElement).toBe(newer);

        await act(async () => {
            fireEvent.keyDown(newer, { key: 'Escape', code: 'Escape' });
            await settle();
        });
        expect(screen.queryByText('Newer')).toBeNull();
        expect(screen.getByText('Older')).toBeTruthy();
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

    it("tints a toast in its color and shows its body as the server's HTML", async () => {
        render(<Toaster />);
        await show({
            status: 'info',
            title: 'Confirmation email sent',
            bodyHtml: '<p>The link in it confirms <strong>mai@example.com</strong>.</p>',
            color: 'info',
        });
        const item = screen.getByText('Confirmation email sent').closest('[data-slot="toast"]') as HTMLElement;
        expect(item.className).toContain('color-info');
        expect(within(item).getByText('mai@example.com').tagName).toBe('STRONG');
        expect(document.getElementById(item.getAttribute('aria-describedby')!)?.textContent).toBe(
            'The link in it confirms mai@example.com.',
        );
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

    it('forgets the undo of a toast that closes without it, and offers again the one that the server kept', async () => {
        const request = vi.fn().mockResolvedValue({ status: 204, data: '', headers: {} });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const undo = (id: string) => ({
            name: 'undo',
            label: 'Undo',
            runUrl: `/admin/comments/undo/${id}`,
            close: true,
            requiresConfirmation: false,
        });
        try {
            render(<Toaster />);
            await show({ status: 'success', title: 'Approve: done for 2', actions: [undo('closed')] });
            fireEvent.click(screen.getByRole('button', { name: 'Close' }));
            await waitFor(() =>
                expect(request).toHaveBeenCalledWith(
                    expect.objectContaining({ method: 'delete', url: '/admin/comments/undo/closed' }),
                ),
            );

            await show({ status: 'success', title: 'Comment approved.', actions: [undo('picked')] });
            fireEvent.click(screen.getByRole('button', { name: 'Undo' }));
            await act(settle);
            expect(post).toHaveBeenCalledWith(
                '/admin/comments/undo/picked',
                {},
                expect.objectContaining({ preserveScroll: true }),
            );
            expect(screen.queryByText('Comment approved.'), 'the Undo closes its toast').toBeNull();
            expect(request).toHaveBeenCalledTimes(1);

            await act(async () => {
                post.mock.lastCall?.[2]?.onHttpException?.({ status: 500, headers: {} } as never);
                await settle();
            });
            expect(screen.queryByText('Comment approved.'), 'nothing is left to undo').toBeNull();

            await act(async () => {
                post.mock.lastCall?.[2]?.onHttpException?.({
                    status: 500,
                    headers: { 'halogen-undo': 'kept' },
                } as never);
                await settle();
            });
            await screen.findByText('Comment approved.');
            expect(screen.getByRole('button', { name: 'Undo' })).toBeTruthy();
        } finally {
            vi.restoreAllMocks();
        }
    });
});
