// @vitest-environment jsdom
import type { NavigationGroup } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../../crates/halogen/resources/lang/en.json';
import ErrorPage from '@/pages/Error';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
    Head: () => null,
}));

afterEach(cleanup);

const drafts: NavigationGroup[] = [
    { items: [{ label: 'My drafts', url: '/write/forge/drafts', activePattern: '/write/forge/drafts*' }] },
];

function renderError(panel: Record<string, unknown>, user: object | null) {
    vi.mocked(usePage).mockReturnValue({
        props: {
            panel: { path: '/admin', locale: 'en', brandName: 'The Forge', loginUrl: '/admin/login', ...panel },
            auth: { user },
            translations,
        },
    } as unknown as ReturnType<typeof usePage>);
    render(<ErrorPage error={{ status: 404, message: '' }} />);
}

describe('the error page', () => {
    it("leads a logged-in user outside a tenant to the panel's home, in a new tab too (UX-014)", () => {
        renderError({}, { id: 1, name: 'Ada' });
        expect(window.history.length).toBe(1);
        expect(screen.getByRole('link', { name: 'Go to Dashboard' }).getAttribute('href')).toBe('/admin');
        expect(screen.queryByRole('link', { name: 'Log in' })).toBeNull();
    });

    it('names the home that a panel without a dashboard leads to (UX-081)', () => {
        renderError(
            { path: '/write/forge', homeUrl: '/write/forge/drafts', navigation: drafts, tenant: {} },
            { id: 2, name: 'Bao' },
        );
        expect(screen.getByRole('link', { name: 'Go to My drafts' }).getAttribute('href')).toBe('/write/forge/drafts');
    });

    it('offers a guest the login', () => {
        renderError({}, null);
        expect(screen.getByRole('link', { name: 'Log in' }).getAttribute('href')).toBe('/admin/login');
        expect(screen.queryByRole('link', { name: /^Go to / })).toBeNull();
    });
});
