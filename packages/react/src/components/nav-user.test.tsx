// @vitest-environment jsdom
import { router, usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import { NavUser } from '@/components/nav-user';
import { SidebarProvider } from '@/components/ui/sidebar';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

function renderMenu(locales?: string[]) {
    vi.mocked(usePage).mockReturnValue({
        url: '/write/forge/drafts/1/edit',
        component: 'Halogen/Resources/Edit',
        props: {
            panel: { path: '/write/forge', locale: 'vi', locales, userMenu: { position: 'topbar' } },
            auth: { user: { id: 1, name: 'Linh Tran', email: 'linh@example.com' } },
            translations,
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

    it('offers no choice in a panel of one language', async () => {
        renderMenu();
        await screen.findByRole('menuitem', { name: /Log out/ });
        expect(screen.queryByText('Language')).toBeNull();
        expect(screen.queryAllByRole('menuitemradio', { name: 'English' })).toHaveLength(0);
    });
});
