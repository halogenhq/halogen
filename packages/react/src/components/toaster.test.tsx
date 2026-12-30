// @vitest-environment jsdom
import { settle } from '@ui-sdk/core/testing';
import { usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen, waitFor } from '@testing-library/react';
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
});
