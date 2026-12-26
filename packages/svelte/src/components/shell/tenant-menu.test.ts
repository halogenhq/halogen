// @vitest-environment jsdom
import type { PanelTenant, RenderHookComponent, TenantItem } from '@halogenhq/core';
import { registerHalogenComponent } from '@halogenhq/core/registry';
import { router } from '@inertiajs/svelte';
import { cleanup, screen, within } from '@testing-library/svelte';
import type { Component } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { english } from '@/test/catalog';
import { fireEvent } from '@/test/events';
import Note from '@/test/note.svelte';
import { page } from '@/test/page.svelte';
import { render } from '@/test/render';
import TenantMenu from '@/test/tenant-menu.svelte';

registerHalogenComponent('TenantMenuNote', () => Promise.resolve({ default: Note as Component<any> }));

const forge: PanelTenant = {
    name: 'The Forge',
    label: 'Current publication',
    url: 'https://example.com/admin/forge',
    menu: {
        items: [{ label: 'Style guide', url: 'https://example.com/admin/forge/style-guide', icon: 'book-open' }],
        profile: { label: 'Publication profile', url: 'https://example.com/admin/forge/profile' },
        billing: { label: 'Billing', url: 'https://example.com/admin/forge/billing' },
        registration: { label: 'Register publication', url: 'https://example.com/admin/new' },
    },
};

const anvil: TenantItem = { name: 'The Anvil', url: 'https://example.com/admin/anvil/posts' };

function renderMenu(
    tenant: PanelTenant | undefined,
    {
        tenants,
        renderHooks = [],
        placement = 'topbar',
        rail = false,
    }: {
        tenants?: TenantItem[];
        renderHooks?: RenderHookComponent[];
        placement?: 'sidebar' | 'topbar';
        rail?: boolean;
    } = {},
) {
    Object.assign(page, { component: 'Halogen/Resources/Index', url: '/admin/forge/posts' });
    page.props = {
        errors: {},
        panel: { path: '/admin', locale: 'en', catalogUrl: english, tenant, renderHooks },
        auth: { user: { id: 1, name: 'Linh Tran', email: 'linh@example.com' } },
        tenants,
    } as never;
    return render(TenantMenu, { placement, rail });
}

const textOf = (element: Element) => element.textContent!.replace(/\s+/g, ' ').trim();

function open() {
    fireEvent.click(screen.getByRole('button', { name: /The Forge/ }));
    return screen.getByRole('dialog', { name: 'Switch tenant' });
}

let reload: ReturnType<typeof vi.spyOn>;

beforeEach(() => {
    reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
    vi.spyOn(router, 'prefetch').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('the tenant menu', () => {
    it("rounds a tenant's avatar's ring as it rounds the avatar (UX-059)", () => {
        renderMenu(forge, { tenants: [anvil] });
        const avatar = within(open())
            .getByRole('link', { name: /The Anvil/ })
            .querySelector('[data-slot="avatar"]')!;
        expect(avatar.className).toContain('after:rounded-lg');
        expect(avatar.className).not.toMatch(/(^|\s)after:rounded-full(\s|$)/);
    });

    it('shows the current tenant by its label and name alone, and asks for the other tenants only once it opens', async () => {
        renderMenu(forge);
        const trigger = screen.getByRole('button', { name: /The Forge/ });
        expect(textOf(trigger)).toBe('Current publication The Forge');
        expect(trigger.querySelector('[data-slot="avatar"]')).toBeNull();
        expect(reload).not.toHaveBeenCalled();

        const menu = open();
        await vi.waitFor(() =>
            expect(reload).toHaveBeenCalledWith(expect.objectContaining({ only: ['tenants'], preserveErrors: true })),
        );
        expect(within(menu).getByLabelText('Loading')).toBeTruthy();
    });

    it("stands for the tenant by its initials on the rail, never by an avatar that repeats the brand's logo", () => {
        const tenant = { ...forge, label: undefined, avatarUrl: '/storage/logos/forge.svg' };
        const { unmount } = renderMenu(tenant, { placement: 'sidebar', rail: true });
        const avatar = screen.getByRole('button', { name: 'The Forge' }).querySelector('[data-slot="avatar"]')!;
        expect(avatar.querySelector('img')).toBeNull();
        expect(textOf(avatar)).toBe('TF');
        const initials = avatar.querySelector<HTMLElement>('[data-slot="avatar-fallback"]')!;
        expect(initials.className).not.toContain('bg-sidebar-accent');
        unmount();

        renderMenu(tenant, { placement: 'sidebar' });
        expect(textOf(screen.getByRole('button', { name: 'The Forge' })), 'the open sidebar names it alone').toBe(
            'The Forge',
        );
    });

    it('renders its render hooks around it, and nothing at all without the menu', async () => {
        const renderHooks: RenderHookComponent[] = [
            { hook: 'tenantMenuBefore', component: 'TenantMenuNote', props: { text: 'Before the menu' } },
            { hook: 'tenantMenuAfter', component: 'TenantMenuNote', props: { text: 'After the menu' } },
        ];
        const { container } = renderMenu(forge, { renderHooks });
        const trigger = screen.getByRole('button', { name: /The Forge/ });
        const before = await screen.findByText('Before the menu');
        const after = await screen.findByText('After the menu');
        expect(before.compareDocumentPosition(trigger) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        expect(trigger.compareDocumentPosition(after) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        cleanup();

        renderMenu({ ...forge, menu: undefined }, { renderHooks });
        expect(screen.queryByRole('button')).toBeNull();
        expect(screen.queryByText('Before the menu')).toBeNull();
        expect(container.textContent!.trim()).toBe('');
    });
});
