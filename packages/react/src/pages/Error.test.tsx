// @vitest-environment jsdom
import type { NavigationGroup } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { cleanup, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import ErrorPage from '@/pages/Error';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
    Head: () => null,
}));

afterEach(cleanup);

const drafts: NavigationGroup[] = [
    { items: [{ label: 'My drafts', url: '/write/forge/drafts', activePattern: '/write/forge/drafts*' }] },
];
const products: NavigationGroup[] = [
    { items: [{ label: 'Products', url: '/admin/products', activePattern: '/admin/products*' }] },
];

function renderError(
    panel: Record<string, unknown>,
    user: object | null,
    error = { status: 404, message: '' },
    denial?: object,
    requestId?: string,
) {
    const props = {
        panel: {
            path: '/admin',
            locale: 'en',
            catalogUrl: english,
            brandName: 'The Forge',
            loginUrl: '/admin/login',
            ...panel,
        },
        auth: { user },
    };
    vi.mocked(usePage).mockReturnValue({ props } as unknown as ReturnType<typeof usePage>);
    return {
        ...render(<ErrorPage error={error} denial={denial} requestId={requestId} />),
        layout: ErrorPage.layout({ ...props, error, denial, requestId } as never),
    };
}

describe('the error page', () => {
    it("leads a logged-in user outside a tenant to the panel's home, in a new tab too (UX-014)", () => {
        renderError({ tenant: null }, { id: 1, name: 'Ada' });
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
        cleanup();
        // Outside a tenant the user has no home yet.
        renderError({ path: '/write', homeUrl: null, tenant: null }, { id: 2, name: 'Bao' });
        expect(screen.getByRole('link', { name: 'Go to The Forge' }).getAttribute('href')).toBe('/write');
    });

    it("leads from a missing record to its list, where the page's breadcrumb leads too", () => {
        window.history.replaceState(null, '', '/write/forge/drafts/999999');
        const { layout } = renderError({ path: '/write/forge', navigation: drafts }, { id: 2, name: 'Bao' });
        expect(screen.getByRole('link', { name: 'Go to My drafts' }).getAttribute('href')).toBe('/write/forge/drafts');
        expect(layout.breadcrumbs?.[0]).toEqual({ title: 'My drafts', href: '/write/forge/drafts' });
        window.history.replaceState(null, '', '/');
    });

    it('leads to the root of a host that the panel serves whole', () => {
        window.history.replaceState(null, '', '/missing');
        renderError({ path: '', tenant: null }, { id: 1, name: 'Ada' });
        expect(screen.getByRole('link', { name: 'Go to Dashboard' }).getAttribute('href')).toBe('/');
    });

    it("says a member's message under the panel's title, with only the ways on in the page", () => {
        const error = { status: 403, message: 'Only editors publish posts.' };
        const { container, layout } = renderError({ navigation: products }, { id: 1, name: 'Ada' }, error);
        expect(layout).toMatchObject({ title: 'No access', description: 'Only editors publish posts.' });
        expect(container.textContent).toBe('Go to Dashboard');
        expect(container.firstElementChild?.classList).not.toContain('justify-center');
    });

    it("keeps a member's empty menu inside the panel, as on a panel without a resource", () => {
        const { container } = renderError({ navigation: [] }, { id: 1, name: 'Ada' });
        expect(container.querySelector('main')).toBeNull();
        expect(screen.getByRole('link', { name: 'Go to Dashboard' })).toBeTruthy();
    });

    it("says a guest's message on a page of its own, centred", () => {
        const { container } = renderError({}, null, { status: 410, message: 'The link expired.' });
        expect(screen.getByRole('heading', { level: 1, name: 'Expired' })).toBeTruthy();
        expect(screen.getByText('The link expired.').tagName).toBe('P');
        expect(container.querySelector('main')?.classList).toContain('text-center');
    });

    it("shows a guest the panel's brand, on a page that a theme finds as it finds the login", () => {
        const { container } = renderError({}, null);
        expect(container.querySelector('main[data-halogen-auth-page]')?.textContent).toContain('The Forge');
        cleanup();
        renderError({ brandLogo: '/logo.svg' }, null);
        expect(screen.getByRole('img', { name: 'The Forge' }).getAttribute('src')).toBe('/logo.svg');
    });

    it('sets the policy to check as code in the header, which the server names in debug', () => {
        const error = { status: 403, message: 'This action is unauthorized.' };
        const denial = { label: 'Products', policyMethod: 'ProductPolicy::view_any' };
        const { layout } = renderError({ navigation: products }, { id: 1, name: 'Ada' }, error, denial);
        const { container } = render(<p>{layout.description}</p>);
        expect(container.textContent).toBe('Products is hidden from you. Check ProductPolicy::view_any.');
        expect(container.querySelector('code')?.textContent).toBe('ProductPolicy::view_any');
    });

    it("gives the ID that the server's log has of a failure, as code", () => {
        const error = { status: 500, message: 'Server Error' };
        renderError({}, null, error, undefined, '4bf92f');
        expect(screen.getByText('4bf92f').tagName).toBe('CODE');
        expect(screen.getByRole('main').textContent).toContain('Try again later. Request ID: 4bf92f');
        cleanup();
        const { layout } = renderError({ navigation: products }, { id: 1, name: 'Ada' }, error, undefined, '4bf92f');
        expect(render(<p>{layout.description}</p>).container.textContent).toBe('Try again later. Request ID: 4bf92f');
    });

    it('fills the button that leads to a page that works, and outlines the other', () => {
        renderError({ navigation: products }, { id: 1, name: 'Ada' }, { status: 500, message: '' });
        const ways = [screen.getByRole('link', { name: 'Go to Dashboard' }), screen.getByRole('button')];
        expect(ways[1].textContent).toBe('Try again');
        expect(ways[0].compareDocumentPosition(ways[1]) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        expect(ways[0].className).toContain('bg-primary');
        expect(ways[1].className).not.toContain('bg-primary');
    });

    it('offers a guest the login', () => {
        renderError({}, null);
        expect(screen.getByRole('link', { name: 'Log in' }).getAttribute('href')).toBe('/admin/login');
        expect(screen.queryByRole('link', { name: /^Go to / })).toBeNull();
    });
});
