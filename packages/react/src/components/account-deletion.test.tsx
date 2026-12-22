// @vitest-environment jsdom
import { router } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { AccountDeletion } from '@/components/account-deletion';
import { english } from '@/test/catalog';

const page = vi.hoisted(() => ({ url: '/write/forge/profile' }));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => ({
        component: 'Halogen/Pages/Show',
        url: page.url,
        props: { panel: { locale: 'en', catalogUrl: english, path: '/write/forge' } },
    }),
}));

beforeEach(() => {
    for (const visit of ['delete', 'replace'] as const) {
        vi.spyOn(router, visit).mockImplementation(() => {});
    }
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    page.url = '/write/forge/profile';
});

const url = 'http://localhost/write/forge/profile';

describe('AccountDeletion', () => {
    it('deletes the account once the user confirms in the dialog', async () => {
        render(<AccountDeletion state={{ url }} />);
        expect(document.querySelector('.section-aside')).not.toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Delete account' }));
        const dialog = screen.getByRole('alertdialog', { name: 'Delete your account?' });
        expect(router.delete).not.toHaveBeenCalled();
        const confirm = within(dialog).getByRole('button', { name: 'Delete account' });
        expect(confirm.classList, 'solid, over the tint of the button that opens').toContain('bg-(--tone)');
        fireEvent.click(confirm);
        await waitFor(() => expect(router.delete).toHaveBeenCalledExactlyOnceWith(url, { preserveScroll: true }));
    });

    it('keeps the account when the user cancels', () => {
        render(<AccountDeletion state={{ url }} />);
        fireEvent.click(screen.getByRole('button', { name: 'Delete account' }));
        fireEvent.click(screen.getByRole('button', { name: 'Cancel' }));
        expect(screen.queryByRole('alertdialog')).toBeNull();
        expect(router.delete).not.toHaveBeenCalled();
    });

    it('shows the reason in place of the button to a user who may not delete their account', () => {
        page.url = '/admin/forge/profile?delete_account=1';
        render(<AccountDeletion state={{ url, denial: 'Staff accounts close from the Staff list.' }} />);
        expect(screen.getByRole('note').textContent).toBe('Staff accounts close from the Staff list.');
        expect(screen.queryByRole('button', { name: 'Delete account' })).toBeNull();
        expect(screen.queryByRole('alertdialog')).toBeNull();
        expect(router.replace).not.toHaveBeenCalled();
    });

    it('opens the dialog again on the page that the confirm page returns to, and drops its query from the URL', async () => {
        page.url = '/write/forge/profile?tab=account&delete_account=1';
        render(<AccountDeletion state={{ url }} />);
        expect(screen.getByRole('alertdialog', { name: 'Delete your account?' })).toBeTruthy();
        await waitFor(() =>
            expect(router.replace).toHaveBeenCalledExactlyOnceWith({
                url: '/write/forge/profile?tab=account',
                preserveScroll: true,
                preserveState: true,
            }),
        );
    });
});
