// @vitest-environment jsdom
import type { NavigationGroup } from '@halogenhq/core';
import { cleanup, screen } from '@testing-library/svelte';
import { describe, expect, it } from 'vitest';
import ContentPart from '@/components/content.svelte';
import ErrorPage, { layout } from '@/pages/Error.svelte';
import { english } from '@/test/catalog';
import { page } from '@/test/page.svelte';
import { render } from '@/test/render';

const drafts: NavigationGroup[] = [
    { items: [{ label: 'My drafts', url: '/write/forge/drafts', activePattern: '/write/forge/drafts*' }] },
];
const products: NavigationGroup[] = [
    { items: [{ label: 'Products', url: '/admin/products', activePattern: '/admin/products*' }] },
];

function renderError(
    panel: object,
    user: object | null,
    error = { status: 404, message: '' },
    denial?: object,
    requestId?: string,
) {
    Object.assign(page.props, {
        panel: {
            path: '/admin',
            locale: 'en',
            catalogUrl: english,
            brandName: 'The Forge',
            loginUrl: '/admin/login',
            ...panel,
        },
        auth: { user },
        error,
        denial,
        requestId,
    });
    return { ...render(ErrorPage, { error, denial, requestId }), layout: layout({ ...page.props } as never) };
}

const linkTo = (name: string) => new URL(screen.getByRole<HTMLAnchorElement>('link', { name }).href).pathname;

describe('the error page', () => {
    it("leads a logged-in user outside a tenant to the panel's home, in a new tab too", () => {
        renderError({ tenant: null }, { id: 1, name: 'Ada' });
        expect(linkTo('Go to Dashboard')).toBe('/admin');
        expect(screen.queryByRole('link', { name: 'Log in' })).toBeNull();
    });

    it('names the home that a panel without a dashboard leads to', () => {
        const user = { id: 2, name: 'Bao' };
        renderError({ path: '/write/forge', homeUrl: '/write/forge/drafts', navigation: drafts, tenant: {} }, user);
        expect(linkTo('Go to My drafts')).toBe('/write/forge/drafts');
        cleanup();
        // Outside a tenant the user has no home yet.
        renderError({ path: '/write', homeUrl: null, tenant: null }, user);
        expect(linkTo('Go to The Forge')).toBe('/write');
    });

    it("leads from a missing record to its list, where the page's breadcrumb leads too", () => {
        window.history.replaceState(null, '', '/write/forge/drafts/999999');
        const { layout } = renderError({ path: '/write/forge', navigation: drafts }, { id: 2, name: 'Bao' });
        expect(linkTo('Go to My drafts')).toBe('/write/forge/drafts');
        expect(layout.breadcrumbs?.[0]).toEqual({ title: 'My drafts', href: '/write/forge/drafts' });
        window.history.replaceState(null, '', '/');
    });

    it('leads to the root of a host that the panel serves whole', () => {
        window.history.replaceState(null, '', '/missing');
        renderError({ path: '', tenant: null }, { id: 1, name: 'Ada' });
        expect(linkTo('Go to Dashboard')).toBe('/');
    });

    it("says a member's message under the panel's title, with only the ways on in the page", () => {
        const error = { status: 403, message: 'Only editors publish posts.' };
        const { container, layout } = renderError({ navigation: products }, { id: 1, name: 'Ada' }, error);
        expect(layout).toMatchObject({ title: 'No access', description: 'Only editors publish posts.' });
        expect(container.textContent.trim()).toBe('Go to Dashboard');
    });

    it("keeps a member's empty menu inside the panel, as on a panel without a resource", () => {
        const { container } = renderError({ navigation: [] }, { id: 1, name: 'Ada' });
        expect(container.querySelector('main')).toBeNull();
        expect(linkTo('Go to Dashboard')).toBe('/admin');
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
        const { container } = render(ContentPart, { of: layout.description });
        expect(container.textContent.trim()).toBe('Products is hidden from you. Check ProductPolicy::view_any.');
        expect(container.querySelector('code')?.textContent).toBe('ProductPolicy::view_any');
    });

    it("gives the ID that the server's log has of a failure, as code", () => {
        const error = { status: 500, message: 'Server Error' };
        renderError({}, null, error, undefined, '4bf92f');
        expect(screen.getByText('4bf92f').tagName).toBe('CODE');
        expect(screen.getByRole('main').textContent).toContain('Try again later. Request ID: 4bf92f');
    });

    it('fills the button that leads to a page that works, and outlines the other', () => {
        renderError({ navigation: products }, { id: 1, name: 'Ada' }, { status: 500, message: '' });
        const ways = [screen.getByRole('link', { name: 'Go to Dashboard' }), screen.getByRole('button')];
        expect(ways[1].textContent?.trim()).toBe('Try again');
        expect(ways[0].compareDocumentPosition(ways[1]) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        expect(ways[0].className).toContain('bg-primary');
        expect(ways[1].className).not.toContain('bg-primary');
    });

    it("says a guest's message on a page of its own, and offers the login", () => {
        renderError({}, null, { status: 410, message: 'The link expired.' });
        expect(screen.getByRole('heading', { level: 1, name: 'Expired' })).toBeTruthy();
        expect(screen.getByText('The link expired.').tagName).toBe('P');
        expect(document.title).toBe('Expired · The Forge');
        expect(linkTo('Log in')).toBe('/admin/login');
        expect(screen.queryByRole('link', { name: /^Go to / })).toBeNull();
    });
});
