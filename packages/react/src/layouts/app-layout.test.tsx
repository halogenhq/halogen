// @vitest-environment jsdom
import type { NavigationGroup, Panel } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { checkPattern } from '@ui-sdk/core/testing';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import { TenantMenuPlaceholder } from '@/components/app-sidebar';
import AppLayout from '@/layouts/app-layout';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
    // The document's title is the app's, which the layout renders none of without one.
    Head: () => null,
    WhenVisible: ({ children }: { children: ReactNode }) => children,
}));

/** The newsroom's desk, with Categories under Posts. */
function newsroom(): NavigationGroup[] {
    return [
        {
            label: 'Newsroom',
            items: [
                {
                    label: 'Posts',
                    url: '/admin/posts',
                    icon: 'newspaper',
                    activePattern: '/admin/posts*',
                    children: [{ label: 'Categories', url: '/admin/categories', activePattern: '/admin/categories*' }],
                },
                {
                    label: 'Comments',
                    url: '/admin/comments',
                    icon: 'message-square',
                    activeIcon: 'message-square-dot',
                    activePattern: '/admin/comments*',
                },
            ],
        },
    ];
}

const member = { id: 1, name: 'Linh Tran', email: 'linh@example.com' };

function renderLayout(url: string, panel: Partial<Panel> = {}, user: typeof member | null = null) {
    const page = {
        url,
        props: {
            panel: {
                path: '/admin',
                locale: 'en',
                timezone: 'UTC',
                brandName: 'The Forge',
                loginField: 'email',
                navigation: newsroom(),
                sidebar: {},
                ...panel,
            },
            auth: { user },
            translations,
        },
    } as unknown as ReturnType<typeof usePage>;
    vi.mocked(usePage).mockReturnValue(page);
    const view = render(
        <AppLayout
            title="Categories"
            breadcrumbs={[{ title: 'Categories', href: '/admin/categories' }, { title: 'Edit' }]}
        >
            <p>Content</p>
        </AppLayout>,
    );
    return { ...view, page };
}

beforeEach(() => {
    vi.spyOn(router, 'prefetch').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('the page heading', () => {
    it('focuses the heading once a slow visit removes the skeleton', async () => {
        const { page } = renderLayout('/admin/categories');
        const visit = { url: new URL('/admin/categories', location.href), method: 'get', only: [] };
        act(() => {
            document.dispatchEvent(new CustomEvent('inertia:start', { detail: { visit } }));
        });
        await waitFor(() => expect(screen.queryByRole('heading', { level: 1 })).toBeNull());
        act(() => {
            document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { type: 'visit', page } }));
        });
        act(() => {
            document.dispatchEvent(new CustomEvent('inertia:finish', { detail: { visit } }));
        });
        expect(document.activeElement).toBe(screen.getByRole('heading', { level: 1 }));
    });

    it('keeps the skip link working while the heading waits for its notice', () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        const { rerender, page } = renderLayout('/admin/categories/1/edit', {
            renderHooks: [{ hook: 'pageHeaderHeadingAfter', component: 'notice', propsKey: 'notice', props: null }],
        });
        expect(reload).toHaveBeenCalledWith(expect.objectContaining({ only: ['renderHookProps'] }));
        expect(screen.queryByRole('heading', { level: 1 })).toBeNull();
        fireEvent.click(screen.getByRole('link', { name: 'Skip to content' }));
        expect(document.activeElement?.getAttribute('aria-busy')).toBe('true');
        vi.mocked(usePage).mockReturnValue({ ...page, props: { ...page.props, renderHookProps: {} } });
        rerender(
            <AppLayout title="Categories">
                <p>Content</p>
            </AppLayout>,
        );
        expect(document.activeElement).toBe(screen.getByRole('heading', { level: 1 }));
    });
});

describe('the sidebar', () => {
    it('nests a child under its parent and marks it current', () => {
        renderLayout('/admin/categories/1/edit');
        const nav = screen.getByRole('navigation', { name: 'Navigation' });
        const posts = within(nav).getByRole('link', { name: 'Posts' });
        const categories = within(nav).getByRole('link', { name: 'Categories' });
        expect(posts.closest('li')?.contains(categories)).toBe(true);
        expect(categories.getAttribute('aria-current')).toBe('page');
        expect(posts.hasAttribute('aria-current')).toBe(false);
    });

    it('is a landmark that holds the navigation and that its toggle controls', () => {
        renderLayout('/admin/posts');
        const sidebar = screen.getByRole('complementary', { name: 'Sidebar' });
        expect(within(sidebar).getByRole('navigation', { name: 'Navigation' })).toBeTruthy();
        const toggle = within(screen.getByRole('banner')).getByRole('button', { name: 'Toggle Sidebar' });
        expect(toggle.getAttribute('aria-controls')).toBe(sidebar.id);
    });

    it('heads the navigation with the tenant menu of a panel with tenants, after the brand', async () => {
        renderLayout(
            '/admin/forge/posts',
            { tenant: { name: 'The Anvil', url: 'https://example.com/admin/anvil', menu: {} } },
            member,
        );
        const sidebar = screen.getByRole('complementary', { name: 'Sidebar' });
        const menu = await within(sidebar).findByRole('button', { name: /The Anvil/ });
        const navigation = within(sidebar).getByRole('navigation', { name: 'Navigation' });
        expect(
            within(sidebar)
                .getByRole('link', { name: /The Forge/ })
                .compareDocumentPosition(menu),
        ).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
        expect(menu.compareDocumentPosition(navigation) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        expect(within(screen.getByRole('banner')).queryByRole('button', { name: /The Anvil/ })).toBeNull();
    });

    it("holds the tenant menu's place, as high as its trigger, while its code loads (UX-062)", () => {
        render(<TenantMenuPlaceholder placement="sidebar" />);
        expect(document.querySelector('[data-slot="skeleton"]')?.className).toContain('h-12');
    });

    it("visits a page of the panel in place, by its path or the application's absolute URL, and leaves for another site", () => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        renderLayout('/admin/posts', {
            navigation: [
                {
                    items: [
                        { label: 'Activity', url: `${window.location.origin}/admin/activity`, activePattern: '' },
                        { label: 'Analytics', url: 'https://analytics.example.com/forge', activePattern: '' },
                    ],
                },
                ...newsroom(),
            ],
        });
        const nav = screen.getByRole('navigation', { name: 'Navigation' });
        fireEvent.click(within(nav).getByRole('link', { name: 'Activity' }));
        expect(visit).toHaveBeenCalledWith(`${window.location.origin}/admin/activity`, expect.anything());
        visit.mockClear();
        const analytics = within(nav).getByRole('link', { name: 'Analytics' });
        analytics.addEventListener('click', (event) => event.preventDefault());
        fireEvent.click(analytics);
        expect(visit).not.toHaveBeenCalled();
    });

    it('shows an item with its active icon while it is current', async () => {
        const { container } = renderLayout('/admin/comments');
        await vi.waitFor(() =>
            expect(container.querySelector('a[href="/admin/comments"] svg.lucide-message-square-dot')).not.toBeNull(),
        );
    });
});

describe('the top navigation', () => {
    it('draws each group in the topbar as a disclosure of its items, and the breadcrumbs above the heading', async () => {
        renderLayout('/admin/categories/1/edit', { topNavigation: true });
        const group = await screen.findByRole('button', { name: 'Newsroom' });
        expect(group.hasAttribute('data-current')).toBe(true);
        const navigation = screen.getAllByRole('navigation', { name: 'Navigation' });
        expect(navigation).toHaveLength(1);
        fireEvent.click(group);
        const categories = await within(navigation[0]).findByRole('link', { name: 'Categories' });
        expect(categories.getAttribute('aria-current')).toBe('page');
        const crumbs = screen.getByRole('navigation', { name: 'Breadcrumb' });
        expect(screen.getByRole('banner').contains(crumbs)).toBe(false);
        await act(async () => {
            await checkPattern(group.parentElement!, 'disclosure');
        });
    });
});

describe('a panel without navigation or without the topbar', () => {
    it('draws no navigation, and the brand in the topbar', () => {
        renderLayout('/admin/posts', { withoutNavigation: true });
        expect(screen.queryByRole('navigation', { name: 'Navigation' })).toBeNull();
        expect(screen.getByRole('banner').textContent).toContain('The Forge');
    });

    it('puts the tenant menu in the topbar, after the brand', async () => {
        renderLayout(
            '/admin/anvil/posts',
            {
                withoutNavigation: true,
                tenant: { name: 'The Anvil', url: 'https://example.com/admin/anvil', menu: {} },
            },
            member,
        );
        expect(await within(screen.getByRole('banner')).findByRole('button', { name: /The Anvil/ })).toBeTruthy();
    });

    it('heads the content with the breadcrumbs after the sidebar toggle', () => {
        renderLayout('/admin/categories/1/edit', { withoutTopbar: true });
        expect(screen.queryByRole('banner')).toBeNull();
        const crumbs = screen.getByRole('navigation', { name: 'Breadcrumb' });
        const heading = screen.getByRole('heading', { name: 'Categories' });
        expect(crumbs.compareDocumentPosition(heading) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        expect(screen.getByRole('button', { name: 'Toggle Sidebar', expanded: true })).toBeTruthy();
    });

    it('heads the content with the breadcrumbs alone without either', () => {
        renderLayout('/admin/categories/1/edit', { withoutNavigation: true, withoutTopbar: true });
        expect(screen.getByRole('navigation', { name: 'Breadcrumb' })).toBeTruthy();
        expect(screen.queryByRole('button', { name: 'Toggle Sidebar' })).toBeNull();
    });
});

describe('the topbar (U9)', () => {
    it("holds the toggle, the breadcrumbs, the search field and the user's avatar last, and the sidebar only the navigation", () => {
        renderLayout('/admin/categories/1/edit', { userMenu: {} }, member);
        const banner = screen.getByRole('banner');
        const order = [
            within(banner).getByRole('button', { name: 'Toggle Sidebar' }),
            within(banner).getByRole('navigation', { name: 'Breadcrumb' }),
            within(banner).getByRole('button', { name: 'Search' }),
            within(banner).getByRole('button', { name: /Linh Tran/ }),
        ];
        for (const [index, element] of order.slice(1).entries())
            expect(order[index].compareDocumentPosition(element) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        expect(order[3].closest('header > div')?.lastElementChild?.contains(order[3])).toBe(true);
        expect(order[2].getAttribute('aria-keyshortcuts')).toMatch(/^(Meta|Control)\+K$/);
        expect(screen.getAllByRole('button', { name: /Linh Tran/ })).toHaveLength(1);
    });

    it("opens the user menu outside the top bar's row, which WebKit would widen by it (UX-007)", async () => {
        renderLayout('/admin/posts', { userMenu: {} }, member);
        const banner = screen.getByRole('banner');
        await act(async () => {
            fireEvent.click(within(banner).getByRole('button', { name: /Linh Tran/ }));
        });
        const menu = await screen.findByRole('menu');
        expect(banner.contains(menu)).toBe(false);
        const avatar = within(banner)
            .getByRole('button', { name: /Linh Tran/ })
            .querySelector('[data-slot="avatar"]');
        expect(avatar?.className).toContain('after:rounded-lg');
    });

    it('opens the command palette from its search field', async () => {
        renderLayout('/admin/posts', { userMenu: {} }, member);
        fireEvent.click(within(screen.getByRole('banner')).getByRole('button', { name: 'Search' }));
        expect(await screen.findByRole('dialog')).toBeTruthy();
    });

    it("puts the user menu at the sidebar's foot when the panel places it there", () => {
        renderLayout('/admin/posts', { userMenu: { position: 'sidebar' } }, member);
        const avatar = screen.getByRole('button', { name: /Linh Tran/ });
        expect(screen.getByRole('banner').contains(avatar)).toBe(false);
    });
});

describe("the shell's frozen CSS hooks", () => {
    it('mark the sidebar, the topbar, the breadcrumbs and the navigation, with the state of each', () => {
        renderLayout('/admin/categories/1/edit');
        const sidebar = screen.getByRole('complementary', { name: 'Sidebar' });
        expect(sidebar.hasAttribute('data-halogen-sidebar')).toBe(true);
        expect(sidebar.getAttribute('data-halogen-state')).toBe('expanded');
        expect(screen.getByRole('banner').hasAttribute('data-halogen-topbar')).toBe(true);
        expect(screen.getByRole('banner').querySelector('[data-halogen-breadcrumbs]')).not.toBeNull();
        const nav = screen.getByRole('navigation', { name: 'Navigation' });
        expect(nav.querySelector('[data-halogen-navigation-group]')?.getAttribute('data-halogen-state')).toBe(
            'expanded',
        );
        const item = (name: string) =>
            within(nav).getByRole('link', { name }).closest('[data-halogen-navigation-item]');
        expect(item('Categories')?.getAttribute('data-halogen-state')).toBe('active');
        expect(item('Posts')?.getAttribute('data-halogen-state')).toBe('inactive');
    });

    it('mark a collapsed sidebar collapsed', () => {
        renderLayout('/admin/posts', { sidebar: { isCollapsed: true } } as Partial<Panel>);
        const sidebar = screen.getByRole('complementary', { name: 'Sidebar' });
        expect(sidebar.getAttribute('data-halogen-state')).toBe('collapsed');
    });
});

describe("the shell's first paint", () => {
    it("sets the panel's density, and draws the sidebar collapsed as the user left it", () => {
        const { container } = renderLayout('/admin/posts', {
            density: 'compact',
            sidebar: { isCollapsed: true },
        } as Partial<Panel>);
        const layout = container.querySelector('[data-halogen-layout]');
        expect(layout?.getAttribute('data-halogen-density')).toBe('compact');
        expect(screen.getByRole('button', { name: 'Toggle Sidebar', expanded: false })).toBeTruthy();
    });
});

/** A window `px` wide, as `matchMedia` answers the theme's `(width < …rem)` queries and the registry reads its width. */
function windowWidth(px: number) {
    vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(px);
    vi.spyOn(window, 'matchMedia').mockImplementation((query) => {
        const rem = /^\(width < ([\d.]+)rem\)$/.exec(query);
        const maxPx = /^\(max-width: (\d+)px\)$/.exec(query);
        return {
            matches: rem ? px < Number(rem[1]) * 16 : maxPx ? px <= Number(maxPx[1]) : false,
            media: query,
            addEventListener: () => {},
            removeEventListener: () => {},
        } as unknown as MediaQueryList;
    });
}

describe("the sidebar's breakpoint", () => {
    it('opens over the page below lg unless the panel sets it, from the toggle that it then names', async () => {
        windowWidth(900);
        renderLayout('/admin/posts');
        expect(screen.queryByRole('complementary', { name: 'Sidebar' })).toBeNull();
        const toggle = within(screen.getByRole('banner')).getByRole('button', { name: 'Toggle Sidebar' });
        expect(toggle.getAttribute('aria-expanded')).toBe('false');
        expect(toggle.hasAttribute('aria-controls')).toBe(false);
        fireEvent.click(toggle);
        const sheet = await screen.findByRole('dialog', { name: 'Sidebar' });
        expect(within(sheet).getByRole('navigation', { name: 'Navigation' })).toBeTruthy();
        expect(toggle.getAttribute('aria-expanded')).toBe('true');
    });

    it('docks from the breakpoint that the panel sets', () => {
        windowWidth(900);
        renderLayout('/admin/posts', { sidebar: { breakpoint: 'md' } });
        expect(screen.getByRole('complementary', { name: 'Sidebar' })).toBeTruthy();
        expect(screen.queryByRole('dialog')).toBeNull();
    });

    it('keeps a sidebar that never collapses off the page on a phone, and opens and closes it from its toggle', async () => {
        windowWidth(390);
        renderLayout('/admin/posts', { sidebar: { collapsible: 'none' } });
        expect(screen.queryByRole('complementary', { name: 'Sidebar' })).toBeNull();
        expect(screen.queryByRole('navigation', { name: 'Navigation' })).toBeNull();
        const toggle = within(screen.getByRole('banner')).getByRole('button', { name: 'Toggle Sidebar' });
        fireEvent.click(toggle);
        const sheet = await screen.findByRole('dialog', { name: 'Sidebar' });
        expect(within(sheet).getByRole('link', { name: 'Posts' })).toBeTruthy();
        fireEvent.click(within(sheet).getByRole('button', { name: 'Close' }));
        await vi.waitFor(() => expect(toggle.getAttribute('aria-expanded')).toBe('false'));
    });
});
