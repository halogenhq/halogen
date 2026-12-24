// @vitest-environment jsdom
import { router } from '@inertiajs/svelte';
import { fireEvent, screen } from '@testing-library/svelte';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { english } from '@/test/catalog';
import { page } from '@/test/page.svelte';
import { render } from '@/test/render';
import UserMenu from '@/test/user-menu.svelte';

afterEach(() => vi.restoreAllMocks());

async function openMenu(locales?: string[]) {
    page.url = '/write/forge/drafts/1/edit';
    Object.assign(page.props, {
        panel: { path: '/write/forge', locale: 'vi', catalogUrl: english, locales, userMenu: { position: 'topbar' } },
        auth: { user: { id: 1, name: 'Linh Tran', email: 'linh@example.com' } },
    });
    render(UserMenu, { placement: 'topbar' });
    await fireEvent.click(screen.getByRole('button', { name: /Linh Tran/ }));
}

function renderGuest(panel: object, placement: 'sidebar' | 'topbar') {
    page.url = '/meetups';
    Object.assign(page.props, {
        panel: { path: '/meetups', locale: 'en', catalogUrl: english, ...panel },
        auth: { user: null },
    });
    return render(UserMenu, { placement });
}

const loginPath = () => new URL(screen.getByRole<HTMLAnchorElement>('link', { name: 'Log in' }).href).pathname;

describe('the user menu', () => {
    it("lists the panel's languages, each in its own, and switches with a visit that keeps the page", async () => {
        const put = vi.spyOn(router, 'put').mockImplementation(() => {});
        await openMenu(['vi', 'en']);
        const vietnamese = await screen.findByRole('menuitemradio', { name: 'Tiếng Việt' });
        const inEnglish = screen.getByRole('menuitemradio', { name: 'English' });
        expect(vietnamese.getAttribute('aria-checked')).toBe('true');
        expect(inEnglish.getAttribute('lang')).toBe('en');

        await fireEvent.click(inEnglish);
        expect(put).toHaveBeenCalledWith(
            '/write/forge/locale',
            { locale: 'en' },
            expect.objectContaining({ preserveScroll: true }),
        );
        // A put keeps the page's state, so a form's unsaved input outlives the switch.
        expect(put.mock.calls[0][2]).not.toHaveProperty('preserveState', false);
    });

    it('offers no choice in a panel of one language', async () => {
        await openMenu();
        await screen.findByRole('menuitem', { name: /Log out/ });
        expect(screen.queryAllByRole('menuitemradio', { name: 'English' })).toHaveLength(0);
    });
});

describe("a guest's way in", () => {
    it("links to the panel's login page where the user menu sits", () => {
        renderGuest({ loginUrl: '/meetups/login' }, 'topbar');
        expect(loginPath()).toBe('/meetups/login');
        expect(screen.queryByRole('button')).toBeNull();
    });

    it("sits at the sidebar's foot in a panel without the bar above the page", () => {
        const { unmount } = renderGuest({ loginUrl: '/meetups/login', withoutTopbar: true }, 'topbar');
        expect(screen.queryByRole('link', { name: 'Log in' })).toBeNull();
        unmount();
        renderGuest({ loginUrl: '/meetups/login', withoutTopbar: true }, 'sidebar');
        expect(loginPath()).toBe('/meetups/login');
    });

    it('draws nothing without a login page to go to', () => {
        const { container } = renderGuest({}, 'topbar');
        expect(container.querySelector('a')).toBeNull();
    });
});
