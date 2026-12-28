// @vitest-environment jsdom
import { fireEvent, screen } from '@testing-library/vue';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import { NavUser } from '@/components/shell/nav-user';
import { SidebarProvider } from '@/components/ui/sidebar';
import { english } from '@/test/catalog';

async function renderMenu() {
    showPage('/write/forge/drafts/1/edit', {
        panel: {
            path: '/write/forge',
            locale: 'vi',
            catalogUrl: english,
            userMenu: { position: 'topbar' },
        },
        auth: { user: { id: 1, name: 'Linh Tran', email: 'linh@example.com' } },
    });
    await render(() => h(SidebarProvider, null, () => h(NavUser, { placement: 'topbar' })));
    await fireEvent.click(screen.getByRole('button', { name: /Linh Tran/ }));
}

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('the user menu', () => {
    it('shows a user without a photo by their initials', async () => {
        await renderMenu();
        const avatar = screen
            .getByRole('button', { name: /Linh Tran/ })
            .querySelector<HTMLElement>('[data-slot="avatar"]')!;
        const initials = avatar.querySelector<HTMLElement>('[data-slot="avatar-fallback"]')!;
        expect(initials.textContent).toBe('LT');
    });
});
