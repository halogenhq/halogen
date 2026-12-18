// @vitest-environment jsdom
import type { PanelTenant, RenderHookComponent, RenderHookProps, TenantItem } from '@halogenhq/core';
import { registerHalogenComponent } from '@halogenhq/core/registry';
import { router, usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import axe from 'axe-core';
import { afterEach, beforeEach, describe, expect, it, onTestFinished, vi } from 'vitest';
import { TenantMenu } from '@/components/shell/tenant-menu';
import { SidebarProvider } from '@/components/ui/sidebar';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
}));

registerHalogenComponent('TenantMenuNote', () =>
    Promise.resolve({ default: ({ props }: RenderHookProps<{ text: string }>) => <p>{props.text}</p> }),
);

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
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/forge/posts',
        component: 'Halogen/Resources/Index',
        props: {
            panel: { path: '/admin', locale: 'en', catalogUrl: english, tenant, renderHooks },
            auth: { user: { id: 1, name: 'Linh Tran', email: 'linh@example.com' } },
            tenants,
        },
    } as unknown as ReturnType<typeof usePage>);
    const menu = <TenantMenu placement={placement} />;
    return render(placement === 'sidebar' ? <SidebarProvider defaultOpen={!rail}>{menu}</SidebarProvider> : menu);
}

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
        expect(trigger.textContent).toBe('Current publicationThe Forge');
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
        expect(avatar.textContent).toBe('TF');
        const initials = avatar.querySelector<HTMLElement>('[data-slot="avatar-fallback"]')!;
        expect(initials.className, "on the card, since the sidebar's accent marks the current item").toContain(
            'bg-card',
        );
        expect(initials.className).not.toContain('bg-sidebar-accent');
        unmount();

        renderMenu(tenant, { placement: 'sidebar' });
        expect(screen.getByRole('button', { name: 'The Forge' }).textContent, 'the open sidebar names it alone').toBe(
            'The Forge',
        );
    });

    it("lists the user's other tenants, then the host's items, the profile, the billing and the registration", async () => {
        renderMenu(forge, { tenants: [anvil] });
        const menu = open();
        const links = within(menu)
            .getAllByRole('link')
            .map((link) => [link.textContent, link.getAttribute('href')]);
        expect(links).toEqual([
            ['TAThe Anvil', 'https://example.com/admin/anvil/posts'],
            ['Style guide', 'https://example.com/admin/forge/style-guide'],
            ['Publication profile', 'https://example.com/admin/forge/profile'],
            ['Billing', 'https://example.com/admin/forge/billing'],
            ['Register publication', 'https://example.com/admin/new'],
        ]);
        expect(within(menu).getByRole('list', { name: 'Switch to' })).toBeTruthy();
        // The current tenant leads, checked, and isn't a link to itself.
        const current = menu.querySelector('[aria-current="true"]')!;
        expect(current.textContent).toBe('TFThe Forge');
        expect(current.querySelector('.lucide-check')).not.toBeNull();
        expect(reload).not.toHaveBeenCalled();
        const { violations } = await axe.run(document.body, {
            runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'] },
            rules: { 'color-contrast': { enabled: false } },
        });
        expect(violations.map(({ id, nodes }) => `${id}: ${nodes.map((node) => node.html).join(', ')}`)).toEqual([]);
    });

    it("visits a tenant on the page's origin, and loads another tenant's host and the panel's own in full", () => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        // jsdom loads no other document, which the browser does for a plain link.
        const stay = (event: Event) => event.preventDefault();
        document.addEventListener('click', stay);
        onTestFinished(() => document.removeEventListener('click', stay));
        const origin = window.location.origin;
        const here = { name: 'The Anvil', url: `${origin}/admin/anvil/posts` };
        const elsewhere = { name: 'The Hammer', url: 'https://hammer.example.com/admin/posts' };
        renderMenu(
            { ...forge, menu: { ...forge.menu, registration: { label: 'Register publication', url: elsewhere.url } } },
            { tenants: [here, elsewhere] },
        );

        fireEvent.click(within(open()).getByRole('link', { name: /The Hammer/ }));
        expect(visit).not.toHaveBeenCalled();
        fireEvent.click(within(open()).getByRole('link', { name: 'Register publication' }));
        expect(visit).not.toHaveBeenCalled();
        fireEvent.click(within(open()).getByRole('link', { name: /The Anvil/ }));
        expect(visit).toHaveBeenCalledWith(here.url, expect.anything());
    });

    it('searches the tenants from ten on, whatever the case and the accents', () => {
        const tenants = Array.from({ length: 9 }, (_, index) => ({
            name: `Title ${index}`,
            url: `https://example.com/admin/title-${index}`,
        }));
        renderMenu(forge, { tenants });
        expect(within(open()).queryByRole('searchbox')).toBeNull();
        cleanup();

        renderMenu(forge, { tenants: [...tenants, { name: 'Tạp chí Rèn', url: 'https://example.com/admin/ren' }] });
        const menu = open();
        fireEvent.change(within(menu).getByRole('searchbox', { name: 'Search tenants' }), {
            target: { value: 'tap chi' },
        });
        expect(within(within(menu).getByRole('list', { name: 'Switch to' })).getAllByRole('link')).toHaveLength(1);
        fireEvent.change(within(menu).getByRole('searchbox'), { target: { value: 'nothing' } });
        expect(within(menu).getByRole('status').textContent).toBe('No tenant matches.');
    });

    it('keeps its items but lists no tenants without the switcher, and never asks for them', async () => {
        renderMenu({ ...forge, menu: { ...forge.menu, withoutSwitcher: true } });
        const menu = open();
        expect(within(menu).getByRole('link', { name: 'Billing' })).toBeTruthy();
        expect(within(menu).queryByRole('list', { name: 'Switch to' })).toBeNull();
        await new Promise((resolve) => setTimeout(resolve, 0));
        expect(reload).not.toHaveBeenCalled();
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
        expect(container.childElementCount).toBe(0);
    });
});
