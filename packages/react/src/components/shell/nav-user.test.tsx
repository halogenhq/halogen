// @vitest-environment jsdom
import { router, usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { NavUser } from '@/components/shell/nav-user';
import { SidebarProvider } from '@/components/ui/sidebar';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

function renderMenu(locales?: string[]) {
    vi.mocked(usePage).mockReturnValue({
        url: '/write/forge/drafts/1/edit',
        component: 'Halogen/Resources/Edit',
        props: {
            panel: {
                path: '/write/forge',
                locale: 'vi',
                catalogUrl: english,
                locales,
                userMenu: { position: 'topbar' },
            },
            auth: { user: { id: 1, name: 'Linh Tran', email: 'linh@example.com' } },
        },
    } as unknown as ReturnType<typeof usePage>);
    render(
        <SidebarProvider>
            <NavUser placement="topbar" />
        </SidebarProvider>,
    );
    fireEvent.click(screen.getByRole('button', { name: /Linh Tran/ }));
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
        renderMenu(['vi', 'en']);
        const vietnamese = await screen.findByRole('menuitemradio', { name: 'Tiếng Việt' });
        const english = screen.getByRole('menuitemradio', { name: 'English' });
        expect(vietnamese.getAttribute('aria-checked')).toBe('true');
        expect(english.getAttribute('lang')).toBe('en');
        expect(screen.getByText('Language')).toBeTruthy();

        fireEvent.click(english);
        expect(put).toHaveBeenCalledWith(
            '/write/forge/locale',
            { locale: 'en' },
            expect.objectContaining({ preserveScroll: true }),
        );
        // A put keeps the page's state, so a form's unsaved input outlives the switch.
        expect(put.mock.calls[0][2]).not.toHaveProperty('preserveState', false);
    });

    it("shows a user without a photo by their initials on a muted circle, as the registry's avatar draws them", () => {
        renderMenu();
        const avatar = screen
            .getByRole('button', { name: /Linh Tran/ })
            .querySelector<HTMLElement>('[data-slot="avatar"]')!;
        expect(avatar.className).toContain('rounded-full');
        expect(avatar.className).toContain('after:rounded-full');
        const initials = avatar.querySelector<HTMLElement>('[data-slot="avatar-fallback"]')!;
        expect(initials.textContent).toBe('LT');
        for (const role of ['rounded-full', 'bg-muted', 'text-muted-foreground'])
            expect(initials.className).toContain(role);
    });

    it('offers no choice in a panel of one language', async () => {
        renderMenu();
        await screen.findByRole('menuitem', { name: /Log out/ });
        expect(screen.queryByText('Language')).toBeNull();
        expect(screen.queryAllByRole('menuitemradio', { name: 'English' })).toHaveLength(0);
    });
});

describe("a guest's way in", () => {
    function renderGuest(panel: Record<string, unknown>, placement: 'sidebar' | 'topbar') {
        vi.mocked(usePage).mockReturnValue({
            url: '/meetups',
            component: 'Halogen/Resources/Index',
            props: { panel: { path: '/meetups', locale: 'en', catalogUrl: english, ...panel }, auth: { user: null } },
        } as unknown as ReturnType<typeof usePage>);
        return render(
            <SidebarProvider>
                <NavUser placement={placement} />
            </SidebarProvider>,
        );
    }

    it("links to the panel's login page where the user menu sits", () => {
        renderGuest({ loginUrl: '/meetups/login' }, 'topbar');
        expect(screen.getByRole('link', { name: 'Log in' }).getAttribute('href')).toBe('/meetups/login');
        expect(screen.queryByRole('button')).toBeNull();
    });

    it("sits at the sidebar's foot in a panel without the bar above the page", () => {
        const { unmount } = renderGuest({ loginUrl: '/meetups/login', withoutTopbar: true }, 'topbar');
        expect(screen.queryByRole('link', { name: 'Log in' })).toBeNull();
        unmount();
        renderGuest({ loginUrl: '/meetups/login', withoutTopbar: true }, 'sidebar');
        expect(screen.getByRole('link', { name: 'Log in' }).getAttribute('href')).toBe('/meetups/login');
    });

    it('draws nothing without a login page to go to', () => {
        const { container } = renderGuest({}, 'topbar');
        expect(container.querySelector('a')).toBeNull();
    });
});
