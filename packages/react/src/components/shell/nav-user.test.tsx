// @vitest-environment jsdom
import { usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { NavUser } from '@/components/shell/nav-user';
import { SidebarProvider } from '@/components/ui/sidebar';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

function renderMenu() {
    vi.mocked(usePage).mockReturnValue({
        url: '/write/forge/drafts/1/edit',
        component: 'Halogen/Resources/Edit',
        props: {
            panel: {
                path: '/write/forge',
                locale: 'vi',
                catalogUrl: english,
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

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('the user menu', () => {
    it('shows a user without a photo by their initials', () => {
        renderMenu();
        const avatar = screen
            .getByRole('button', { name: /Linh Tran/ })
            .querySelector<HTMLElement>('[data-slot="avatar"]')!;
        const initials = avatar.querySelector<HTMLElement>('[data-slot="avatar-fallback"]')!;
        expect(initials.textContent).toBe('LT');
    });
});
