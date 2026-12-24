// @vitest-environment jsdom
import { router } from '@inertiajs/vue3';
import { fireEvent, screen } from '@testing-library/vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import { NavUser } from '@/components/shell/nav-user';
import { SidebarProvider } from '@/components/ui/sidebar';
import { english } from '@/test/catalog';

async function renderMenu(locales?: string[]) {
    showPage('/write/forge/drafts/1/edit', {
        panel: {
            path: '/write/forge',
            locale: 'vi',
            catalogUrl: english,
            locales,
            userMenu: { position: 'topbar' },
        },
        auth: { user: { id: 1, name: 'Linh Tran', email: 'linh@example.com' } },
    });
    await render(() => h(SidebarProvider, null, () => h(NavUser, { placement: 'topbar' })));
    await fireEvent.click(screen.getByRole('button', { name: /Linh Tran/ }));
}

let put: ReturnType<typeof vi.spyOn>;

beforeEach(() => {
    put = vi.spyOn(router, 'put').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('the user menu', () => {
    it("lists the panel's languages, each in its own, and switches with a visit that keeps the page", async () => {
        await renderMenu(['vi', 'en']);
        const vietnamese = await screen.findByRole('menuitemradio', { name: 'Tiếng Việt' });
        const english = screen.getByRole('menuitemradio', { name: 'English' });
        expect(vietnamese.getAttribute('aria-checked')).toBe('true');
        expect(english.getAttribute('lang')).toBe('en');
        expect(screen.getByText('Language')).toBeTruthy();

        await fireEvent.click(english);
        expect(put).toHaveBeenCalledWith(
            '/write/forge/locale',
            { locale: 'en' },
            expect.objectContaining({ preserveScroll: true }),
        );
        // A put keeps the page's state, so a form's unsaved input outlives the switch.
        expect(put.mock.calls[0][2]).not.toHaveProperty('preserveState', false);
    });

    it("shows a user without a photo by their initials in their name's tone", async () => {
        await renderMenu();
        const avatar = screen
            .getByRole('button', { name: /Linh Tran/ })
            .querySelector<HTMLElement>('[data-slot="avatar"]')!;
        expect(avatar.className).toContain('rounded-full');
        expect(avatar.className).toContain('after:rounded-full');
        const initials = avatar.querySelector<HTMLElement>('[data-slot="avatar-fallback"]')!;
        expect(initials.textContent).toBe('LT');
        for (const role of ['rounded-full', 'bg-secondary', 'text-secondary-foreground'])
            expect(initials.className).toContain(role);
    });

    it('offers no choice in a panel of one language', async () => {
        await renderMenu();
        await screen.findByRole('menuitem', { name: /Log out/ });
        expect(screen.queryByText('Language')).toBeNull();
        expect(screen.queryAllByRole('menuitemradio', { name: 'English' })).toHaveLength(0);
    });
});

describe("a guest's way in", () => {
    async function renderGuest(panel: Record<string, unknown>, placement: 'sidebar' | 'topbar') {
        showPage('/meetups', {
            panel: { path: '/meetups', locale: 'en', catalogUrl: english, ...panel },
            auth: { user: null },
        });
        return await render(() => h(SidebarProvider, null, () => h(NavUser, { placement })));
    }

    it("links to the panel's login page where the user menu sits", async () => {
        await renderGuest({ loginUrl: '/meetups/login' }, 'topbar');
        expect(screen.getByRole('link', { name: 'Log in' }).getAttribute('href')).toBe('/meetups/login');
        expect(screen.queryByRole('button')).toBeNull();
    });

    it("sits at the sidebar's foot in a panel without the bar above the page", async () => {
        const { unmount } = await renderGuest({ loginUrl: '/meetups/login', withoutTopbar: true }, 'topbar');
        expect(screen.queryByRole('link', { name: 'Log in' })).toBeNull();
        unmount();
        await renderGuest({ loginUrl: '/meetups/login', withoutTopbar: true }, 'sidebar');
        expect(screen.getByRole('link', { name: 'Log in' }).getAttribute('href')).toBe('/meetups/login');
    });

    it('draws nothing without a login page to go to', async () => {
        const { container } = await renderGuest({}, 'topbar');
        expect(container.querySelector('a')).toBeNull();
    });
});
