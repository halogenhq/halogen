// @vitest-environment jsdom
import type { BreadcrumbItem, NavigationGroup, Panel, RenderHookProps } from '@halogenhq/core';
import { registerHalogenComponent } from '@halogenhq/core/registry';
import { router } from '@inertiajs/vue3';
import { setPlatform } from '@ui-sdk/core/testing';
import { fireEvent, screen, waitFor, within } from '@testing-library/vue';
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { h, type SetupContext, type VNode } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import { after } from '@/test/after';
import { page } from '@/test/page';
import { TenantMenuPlaceholder } from '@/components/shell/app-sidebar';
import AppLayout from '@/layouts/app-layout.vue';
import AuthLayout from '@/layouts/auth-layout.vue';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/vue3', async (original) => ({
    ...(await original<typeof import('@inertiajs/vue3')>()),
    usePage: () => page,
    // The document's title is the app's, which the layout renders none of without one.
    Head: () => null,
    WhenVisible: (_: object, { slots }: SetupContext) => slots.default?.(),
}));

// The newsroom's desk, with Categories under Posts.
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

async function renderLayout(
    url: string,
    panel: Partial<Panel> = {},
    user: typeof member | null = null,
    props: Record<string, unknown> = {},
    breadcrumbs: BreadcrumbItem[] = [{ title: 'Categories', href: '/admin/categories' }, { title: 'Edit' }],
    actions?: VNode,
) {
    showPage(url, {
        ...props,
        panel: {
            path: '/admin',
            locale: 'en',
            catalogUrl: english,
            timezone: 'UTC',
            brandName: 'The Forge',
            loginField: 'email',
            navigation: newsroom(),
            sidebar: {},
            ...panel,
        },
        auth: { user },
    });
    const view = await render(() =>
        h(AppLayout, { title: 'Categories', breadcrumbs, actions }, () => h('p', null, 'Content')),
    );
    return view;
}

beforeEach(() => {
    vi.spyOn(router, 'prefetch').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

// Inertia hands a persistent layout the page's props beside the ones its `layout` returns, and a list's own `filters`
// are its filters' schemas.
describe("a page's own props", () => {
    it("leave a list's filter schemas out of the header", async () => {
        await renderLayout('/admin/posts');
        const filters = [{ component: 'SelectFilter', name: 'stage', label: 'Stage' }];
        const props = { title: 'Posts', filters } as unknown as InstanceType<typeof AppLayout>['$props'];
        await render(() => h(AppLayout, props, () => h('p', null, 'List')));
        expect(screen.getByText('List')).toBeTruthy();
        for (const row of document.querySelectorAll('.page-header-row')) expect(row.nextElementSibling).toBeNull();
    });
});

describe('the page heading', () => {
    // The page that a slow visit leaves is hidden by a class, whose rule the tests have no stylesheet for.
    beforeAll(() => {
        const style = document.createElement('style');
        style.textContent = '.invisible { visibility: hidden }';
        document.head.append(style);
        return () => style.remove();
    });

    it.each([
        ['/admin/comments', 'Comments'],
        ['/admin', 'Dashboard'],
        ['/admin/comments/1', null],
    ])(
        'is the label of the item that a slow visit to %s goes to, and the page is focused as it lands',
        async (to, label) => {
            await renderLayout('/admin/categories');
            const visit = {
                id: 'visit-1',
                url: new URL(to, location.href),
                method: 'get',
                only: [],
                except: [],
                reset: [],
            };
            await after(() => {
                document.dispatchEvent(new CustomEvent('inertia:before', { detail: { visit } }));
            });
            await waitFor(() => expect(document.querySelector('[aria-busy="true"]')).toBeTruthy());
            expect(screen.queryByRole('heading', { level: 1 })?.textContent ?? null).toBe(label);
            await after(() => {
                document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { type: 'visit', page } }));
            });
            await after(() => {
                document.dispatchEvent(new CustomEvent('inertia:finish', { detail: { visit } }));
            });
            expect(document.activeElement).toBe(screen.getByRole('heading', { level: 1 }));
        },
    );

    it('draws with the props that a notice beside it computed, without a request', async () => {
        const reload = vi.spyOn(router, 'reload').mockImplementation(() => {});
        registerHalogenComponent('Notice', () =>
            Promise.resolve({
                default: ({ props }: RenderHookProps<{ count: number }>) => h('p', null, `${props.count} old links`),
            }),
        );
        await renderLayout(
            '/admin/categories/1/edit',
            { renderHooks: [{ hook: 'pageHeaderHeadingAfter', component: 'Notice', propsKey: '0', props: null }] },
            null,
            { pageHookProps: { 0: { count: 2 } } },
        );
        expect(screen.getByRole('heading', { level: 1 })).toBeTruthy();
        expect(await screen.findByText('2 old links')).toBeTruthy();
        expect(reload).not.toHaveBeenCalled();
    });
});

describe('the sidebar', () => {
    it('heads the navigation with the tenant menu of a panel with tenants, after the brand', async () => {
        await renderLayout(
            '/admin/forge/posts',
            { tenant: { name: 'The Anvil', url: 'https://example.com/admin/anvil', menu: {} } },
            member,
        );
        const sidebar = screen.getByRole('complementary', { name: 'Sidebar' });
        const menu = await within(sidebar).findByRole('button', { name: /The Anvil/ });
        // The brand row above shows the logo, so the open sidebar's trigger names the tenant alone.
        expect(within(sidebar).getByRole('button', { name: 'The Anvil' })).toBe(menu);
        expect(menu.querySelector('[data-slot="avatar"]')).toBeNull();
        expect(menu.className).toMatch(/(^|\s)h-12(\s|$)/);
        const navigation = within(sidebar).getByRole('navigation', { name: 'Navigation' });
        expect(
            within(sidebar)
                .getByRole('link', { name: /The Forge/ })
                .compareDocumentPosition(menu),
        ).toBe(Node.DOCUMENT_POSITION_FOLLOWING);
        expect(menu.compareDocumentPosition(navigation) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        expect(within(screen.getByRole('banner')).queryByRole('button', { name: /The Anvil/ })).toBeNull();
    });

    it("holds the tenant menu's place, as high as its trigger, while its code loads (UX-062)", async () => {
        await render(() => [
            h(TenantMenuPlaceholder, { placement: 'sidebar' }),
            h(TenantMenuPlaceholder, { placement: 'topbar' }),
        ]);
        const [sidebar, topbar] = document.querySelectorAll('[data-slot="skeleton"]');
        expect(sidebar.className).toMatch(/(^|\s)h-12(\s|$)/);
        expect(topbar.className).toMatch(/(^|\s)h-10(\s|$)/);
    });

    it('draws an icon on every item, in groups too, and none on a child', async () => {
        await renderLayout('/admin/posts', {
            navigation: newsroom().map((group) => ({ ...group, icon: 'newspaper' })),
        });
        const nav = screen.getByRole('navigation', { name: 'Navigation' });
        for (const name of ['Dashboard', 'Posts', 'Comments']) {
            await vi.waitFor(() => expect(within(nav).getByRole('link', { name }).querySelector('svg')).not.toBeNull());
        }
        expect(within(nav).getByRole('link', { name: 'Categories' }).querySelector('svg')).toBeNull();
    });

    it('heads a group with its label alone', async () => {
        const { container } = await renderLayout('/admin/posts', {
            navigation: newsroom().map((group) => ({ ...group, icon: 'newspaper', collapsible: true })),
        });
        const label = container.querySelector<HTMLElement>('[data-sidebar="group-label"]')!;
        expect(label.textContent).toBe('Newsroom');
        const icons = label.querySelectorAll('svg');
        expect(icons, 'its chevron alone').toHaveLength(1);
        expect(icons[0].classList.contains('lucide-chevron-right')).toBe(true);
    });

    it('draws a count as plain tabular text, tinted only by a status colour', async () => {
        const { container } = await renderLayout('/admin/posts', {}, null, {
            navigationBadges: {
                '/admin/posts': { label: '12' },
                '/admin/comments': { label: '4', color: 'warning', tooltip: 'Comments awaiting review' },
            },
        });
        const [posts, comments] = container.querySelectorAll<HTMLElement>('[data-sidebar="menu-badge"]');
        for (const count of [posts, comments]) expect(count.className).toContain('tabular-nums');
        expect(posts.innerHTML).toBe('12');
        expect(posts.className).not.toContain('primary');
        expect(comments.className).toContain('text-(--tone-text) color-warning');
        const label = comments.firstElementChild!;
        expect(label.className).toBe('pointer-events-auto');
        expect(label.textContent?.trim()).toBe('4Comments awaiting review');
        const link = screen.getByRole('link', { name: 'Comments' });
        expect(link.getAttribute('aria-describedby')).toBe(comments.id);
    });

    it("dots a count on the rail in its tone, and a group's menu in its most urgent count's", async () => {
        const badges = {
            '/admin/posts': { label: '12' },
            '/admin/categories': { label: '2', color: 'danger' },
            '/admin/comments': { label: '4', color: 'warning' },
        };
        const dots = (container: HTMLElement) =>
            [...container.querySelectorAll<HTMLElement>('span[aria-hidden="true"].size-2')].map((dot) => dot.className);
        const flat = await renderLayout('/admin/posts', { sidebar: { isCollapsed: true } } as Partial<Panel>, null, {
            navigationBadges: badges,
        });
        const [posts, comments] = dots(flat.container);
        for (const dot of [posts, comments]) expect(dot).toContain('bg-current');
        expect(`${posts} ${comments}`).not.toContain('bg-primary');
        expect(comments).toContain('text-(--tone-text) color-warning');
        cleanup();

        const menu = await renderLayout(
            '/admin/posts',
            {
                sidebar: { isCollapsed: true },
                navigation: newsroom().map((group) => ({ ...group, icon: 'newspaper' })),
            } as Partial<Panel>,
            null,
            { navigationBadges: badges },
        );
        const [group] = dots(menu.container);
        expect(dots(menu.container)).toHaveLength(1);
        expect(group).toContain('text-(--tone-text) color-danger');
    });

    it('shows an item with its active icon while it is current', async () => {
        const { container } = await renderLayout('/admin/comments');
        await vi.waitFor(() =>
            expect(container.querySelector('a[href="/admin/comments"] svg.lucide-message-square-dot')).not.toBeNull(),
        );
    });
});

describe("the page's name in the top bar", () => {
    let report: (entry: object) => Promise<void>;

    beforeEach(() => {
        vi.stubGlobal(
            'IntersectionObserver',
            class {
                observe = vi.fn();
                disconnect = vi.fn();
                constructor(callback: IntersectionObserverCallback) {
                    report = (entry) => after(() => callback([entry as IntersectionObserverEntry], this as never));
                }
            },
        );
    });

    afterEach(() => vi.unstubAllGlobals());

    const inBar = () => within(screen.getByRole('banner')).queryByText('Categories', { selector: '[aria-hidden]' });
    const above = { isIntersecting: false, boundingClientRect: { height: 28, top: -40 } };

    it('shows without its sidebar once the heading has scrolled under the bar, and is no second heading', async () => {
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        await renderLayout('/admin/categories', {}, null, {}, []);
        expect(inBar()).toBeNull();
        await report({ isIntersecting: false, boundingClientRect: { height: 28, top: 900 } });
        expect(inBar(), 'the heading is further down').toBeNull();
        await report({ isIntersecting: false, boundingClientRect: { height: 0, top: 0 } });
        expect(inBar(), 'a slow visit hides it').toBeNull();
        await report(above);
        expect(inBar()).toBeTruthy();
        expect(screen.getAllByRole('heading', { level: 1 })).toHaveLength(1);
        await report({ isIntersecting: true, boundingClientRect: { height: 28, top: 80 } });
        expect(inBar()).toBeNull();
    });

    it("moves the page's actions to a phone's bar with it, and back", async () => {
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        await renderLayout('/admin/categories', {}, null, {}, [], h('button', null, 'New category'));
        const action = () => screen.getByRole('button', { name: 'New category' });
        expect(action().closest('[data-halogen-page-header]')).toBeTruthy();
        await report(above);
        expect(action().closest('[data-page-actions-bar]')).toBeTruthy();
        await report({ isIntersecting: true, boundingClientRect: { height: 28, top: 80 } });
        expect(action().closest('[data-halogen-page-header]')).toBeTruthy();
    });

    it('stays out beside the open sidebar, whose item names the page', async () => {
        await renderLayout('/admin/categories', {}, null, {}, []);
        await report(above);
        expect(inBar()).toBeNull();
    });
});

describe('the sidebar beside a docked side panel', () => {
    const state = () => screen.getByRole('complementary', { name: 'Sidebar' }).getAttribute('data-halogen-state');
    const press = async (name: string) => await fireEvent.click(screen.getByRole('button', { name }));
    const panel = { assistant: { conversationsUrl: '/admin/assistant/conversations' } } as Partial<Panel>;

    it('stays open on a window with room for both', async () => {
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1440);
        await renderLayout('/admin/posts', panel, member);
        await press('Open the assistant');
        expect(state()).toBe('expanded');
    });
});

describe('a panel without navigation or without the topbar', () => {
    it('puts the tenant menu in the topbar, after the brand', async () => {
        await renderLayout(
            '/admin/anvil/posts',
            {
                withoutNavigation: true,
                tenant: { name: 'The Anvil', url: 'https://example.com/admin/anvil', menu: {} },
            },
            member,
        );
        const trigger = await within(screen.getByRole('banner')).findByRole('button', { name: /The Anvil/ });
        expect(trigger.querySelector('[data-slot="avatar"]')).toBeNull();
        expect(trigger.className, "as high as its placeholder's h-10").toMatch(/(^|\s)h-10(\s|$)/);
    });
});

describe('the topbar (U9)', () => {
    it('divides the toggle from the breadcrumbs, and from nothing when none follow it', async () => {
        const divider = () => screen.getByRole('banner').querySelector<HTMLElement>('[data-slot="separator"]');
        const { unmount } = await renderLayout('/admin/categories/1/edit');
        const crumbs = within(screen.getByRole('banner')).getByRole('navigation', { name: 'Breadcrumb' });
        expect(divider()!.compareDocumentPosition(crumbs) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        expect(divider()!.className, 'whose link back takes its room on a phone').toContain('max-sm:hidden');
        unmount();

        await renderLayout('/admin/categories/1/edit', { withoutBreadcrumbs: true });
        expect(within(screen.getByRole('banner')).getByRole('button', { name: 'Toggle sidebar' })).toBeTruthy();
        expect(divider()).toBeNull();
    });

    it('names the record of a page of its own above the heading on a phone, and not twice', async () => {
        const crumbs = [
            { title: 'Posts', href: '/admin/posts' },
            { title: 'Rust 1.92 in practice', href: '/admin/posts/1' },
        ];
        const subNavigation = ['', '/edit', '/comments'].map((page) => ({ url: `/admin/posts/1${page}` }));
        const named = () => document.querySelector('[data-halogen-page-header] p');
        await renderLayout('/admin/posts/1/comments', {}, null, { subNavigation }, [...crumbs, { title: 'Comments' }]);
        expect(named()?.textContent).toBe('Rust 1.92 in practice');
        expect(named()?.className).toContain('sm:hidden');
        cleanup();

        crumbs[1].title = 'Categories';
        await renderLayout('/admin/posts/1/edit', {}, null, { subNavigation }, [...crumbs, { title: 'Edit' }]);
        expect(named(), 'whose heading names it').toBeNull();
    });

    it("opens the user menu outside the top bar's row, which WebKit would widen by it (UX-007)", async () => {
        await renderLayout('/admin/posts', { userMenu: {} }, member);
        const banner = screen.getByRole('banner');
        await after(async () => {
            await fireEvent.click(within(banner).getByRole('button', { name: /Linh Tran/ }));
        });
        const menu = await screen.findByRole('menu');
        expect(banner.contains(menu)).toBe(false);
        const avatar = within(banner)
            .getByRole('button', { name: /Linh Tran/ })
            .querySelector('[data-slot="avatar"]');
        expect(avatar?.className).toContain('after:rounded-full');
        expect(avatar?.className).not.toContain('rounded-lg');
    });

    it("has the focus in the palette's field as soon as the shortcut has run, for the letter typed next", async () => {
        setPlatform('other');
        await renderLayout('/admin/posts', { userMenu: {} }, member);
        await fireEvent.keyDown(document.body, { key: 'k', code: 'KeyK', ctrlKey: true });
        expect(document.activeElement).toBe(within(screen.getByRole('dialog')).getByRole('combobox'));
    });

    it('opens the command palette from its search field', async () => {
        await renderLayout('/admin/posts', { userMenu: {} }, member);
        await fireEvent.click(within(screen.getByRole('banner')).getByRole('button', { name: 'Search' }));
        expect(await screen.findByRole('dialog')).toBeTruthy();
    });
});

describe("the environment's indicator", () => {
    const environment = { label: 'Staging', color: 'warning' } as const;
    const line = () => document.querySelector('[data-halogen-environment="line"]');
    const badge = () => screen.getByText('Environment: Staging').closest('[data-halogen-environment="badge"]');

    it('heads the window with a line, and names the environment before the search field', async () => {
        await renderLayout('/admin/posts', { environment });
        expect(line()?.getAttribute('aria-hidden')).toBe('true');
        expect(line()?.getAttribute('data-halogen-color')).toBe('warning');
        expect(badge()?.querySelector('[data-halogen-badge]')?.getAttribute('data-halogen-color')).toBe('warning');
        const search = within(screen.getByRole('banner')).getByRole('button', { name: 'Search' });
        expect(badge()!.compareDocumentPosition(search) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    });

    it("leaves a phone's top bar to the page's name, and its words to a screen reader", async () => {
        await renderLayout('/admin/posts', { environment });
        expect(badge()?.querySelector('[data-halogen-badge]')?.closest('.max-sm\\:hidden')).toBeTruthy();
        expect(screen.getByText('Environment: Staging').closest('.max-sm\\:hidden')).toBeNull();
    });

    it("names it in the breadcrumbs' row of a panel without the topbar", async () => {
        await renderLayout('/admin/categories/1/edit', { environment, withoutTopbar: true });
        const crumbs = screen.getByRole('navigation', { name: 'Breadcrumb' });
        expect(badge()?.parentElement).toBe(crumbs.parentElement);
        expect(line()).toBeTruthy();
    });

    it('marks a guest page too, beside the brand', async () => {
        await renderLayout('/admin/login', { environment });
        cleanup();
        await render(() => h(AuthLayout, { title: 'Log in' }, () => h('p', null, 'Form')));
        expect(line()).toBeTruthy();
        expect(badge()?.parentElement?.textContent).toContain('The Forge');
    });
});

describe("the shell's frozen CSS hooks", () => {
    it('mark the sidebar, the topbar, the breadcrumbs and the navigation, with the state of each', async () => {
        await renderLayout('/admin/categories/1/edit');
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

    it('mark a collapsed sidebar collapsed', async () => {
        await renderLayout('/admin/posts', { sidebar: { isCollapsed: true } } as Partial<Panel>);
        const sidebar = screen.getByRole('complementary', { name: 'Sidebar' });
        expect(sidebar.getAttribute('data-halogen-state')).toBe('collapsed');
    });
});

describe("the shell's first paint", () => {
    it("sets the panel's density, and draws the sidebar collapsed as the user left it", async () => {
        const { container } = await renderLayout('/admin/posts', {
            density: 'compact',
            sidebar: { isCollapsed: true },
        } as Partial<Panel>);
        const layout = container.querySelector('[data-halogen-layout]');
        expect(layout?.getAttribute('data-halogen-density')).toBe('compact');
        expect(screen.getByRole('button', { name: 'Toggle sidebar', expanded: false })).toBeTruthy();
    });
});
