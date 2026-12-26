// @vitest-environment jsdom
import type { NavigationGroup } from '@halogenhq/core';
import { screen } from '@testing-library/vue';
import { h } from 'vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import ErrorPage, { errorLayout } from '@/pages/Error.vue';
import { page } from '@/test/page';
import { english } from '@/test/catalog';
import { cleanup, render, showPage } from '@/test/draw';

// The app's Inertia plugin gives `Head` its provider.
vi.mock('@inertiajs/vue3', async (original) => ({
    ...(await original<typeof import('@inertiajs/vue3')>()),
    usePage: () => page,
    Head: () => null,
}));

afterEach(cleanup);

const drafts: NavigationGroup[] = [
    { items: [{ label: 'My drafts', url: '/write/forge/drafts', activePattern: '/write/forge/drafts*' }] },
];

async function renderError(panel: Record<string, unknown>, user: object | null, error = { status: 404, message: '' }) {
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
    showPage('/admin/missing', props);
    return { ...(await render(() => h(ErrorPage, { error }))), layout: errorLayout({ ...props, error } as never) };
}

describe('the error page', () => {
    it("leads a logged-in user outside a tenant to the panel's home, in a new tab too (UX-014)", async () => {
        await renderError({}, { id: 1, name: 'Ada' });
        expect(window.history.length).toBe(1);
        expect(screen.getByRole('link', { name: 'Go to Dashboard' }).getAttribute('href')).toBe('/admin');
        expect(screen.queryByRole('link', { name: 'Log in' })).toBeNull();
    });

    it('names the home that a panel without a dashboard leads to (UX-081)', async () => {
        await renderError(
            { path: '/write/forge', homeUrl: '/write/forge/drafts', navigation: drafts, tenant: {} },
            { id: 2, name: 'Bao' },
        );
        expect(screen.getByRole('link', { name: 'Go to My drafts' }).getAttribute('href')).toBe('/write/forge/drafts');
        cleanup();
        // Outside a tenant the user has no home yet.
        await renderError({ path: '/write', homeUrl: null }, { id: 2, name: 'Bao' });
        expect(screen.getByRole('link', { name: 'Go to The Forge' }).getAttribute('href')).toBe('/write');
    });

    it("leads from a missing record to its list, where the page's breadcrumb leads too", async () => {
        window.history.replaceState(null, '', '/write/forge/drafts/999999');
        const { layout } = await renderError({ path: '/write/forge', navigation: drafts }, { id: 2, name: 'Bao' });
        expect(screen.getByRole('link', { name: 'Go to My drafts' }).getAttribute('href')).toBe('/write/forge/drafts');
        expect(layout.breadcrumbs?.[0]).toEqual({ title: 'My drafts', href: '/write/forge/drafts' });
        window.history.replaceState(null, '', '/');
    });

    it('leads to the root of a host that the panel serves whole', async () => {
        await renderError({ path: '' }, { id: 1, name: 'Ada' });
        expect(screen.getByRole('link', { name: 'Go to Dashboard' }).getAttribute('href')).toBe('/');
    });

    it("says a member's message under the panel's title, with only the ways on in the page", async () => {
        const error = { status: 403, message: 'Only editors publish posts.' };
        const { container, layout } = await renderError({ navigation: drafts }, { id: 1, name: 'Ada' }, error);
        expect(layout).toMatchObject({ title: 'No access', description: 'Only editors publish posts.' });
        expect(container.textContent?.trim()).toBe('Go to Dashboard');
        expect(container.firstElementChild?.classList).not.toContain('justify-center');
    });

    it("keeps a member's empty menu inside the panel, as on a panel without a resource", async () => {
        const { container } = await renderError({ navigation: [] }, { id: 1, name: 'Ada' });
        expect(container.querySelector('main')).toBeNull();
        expect(screen.getByRole('link', { name: 'Go to Dashboard' })).toBeTruthy();
    });

    it("says a guest's message on a page of its own, centred", async () => {
        const { container } = await renderError({}, null, { status: 410, message: 'The link expired.' });
        expect(screen.getByRole('heading', { level: 1, name: 'Expired' })).toBeTruthy();
        expect(screen.getByText('The link expired.').tagName).toBe('P');
        expect(container.querySelector('main')?.classList).toContain('text-center');
    });

    it('offers a guest the login', async () => {
        await renderError({}, null);
        expect(screen.getByRole('link', { name: 'Log in' }).getAttribute('href')).toBe('/admin/login');
        expect(screen.queryByRole('link', { name: /^Go to / })).toBeNull();
    });
});
