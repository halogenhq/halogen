// @vitest-environment jsdom
import type { BreadcrumbItem, NavigationGroup, Panel } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { checkPattern } from '@ui-sdk/core/testing';
import { act, cleanup, fireEvent, render, screen, waitFor, within } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import contrast from '../../../core/css/contrast.json';
import { TenantMenuPlaceholder } from '@/components/shell/app-sidebar';
import AppLayout from '@/layouts/app-layout';
import AuthLayout from '@/layouts/auth-layout';
import { english } from '@/test/catalog';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
    // The document's title is the app's, which the layout renders none of without one.
    Head: () => null,
    WhenVisible: ({ children }: { children: ReactNode }) => children,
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

function renderLayout(
    url: string,
    panel: Partial<Panel> = {},
    user: typeof member | null = null,
    props: Record<string, unknown> = {},
    breadcrumbs: BreadcrumbItem[] = [{ title: 'Categories', href: '/admin/categories' }, { title: 'Edit' }],
) {
    const page = {
        url,
        props: {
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
        },
    } as unknown as ReturnType<typeof usePage>;
    vi.mocked(usePage).mockReturnValue(page);
    const view = render(
        <AppLayout title="Categories" breadcrumbs={breadcrumbs}>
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

// Inertia hands a persistent layout the page's props beside the ones its `layout` returns, and a list's own `filters`
// are its filters' schemas.
describe("a page's own props", () => {
    it("leave a list's filter schemas out of the header", () => {
        renderLayout('/admin/posts');
        const filters = [{ component: 'SelectFilter', name: 'stage', label: 'Stage' }];
        const props = { title: 'Posts', filters } as unknown as Parameters<typeof AppLayout>[0];
        render(
            <AppLayout {...props}>
                <p>List</p>
            </AppLayout>,
        );
        expect(screen.getByText('List')).toBeTruthy();
        for (const row of document.querySelectorAll('.page-header-row')) expect(row.nextElementSibling).toBeNull();
    });
});

describe('the page heading', () => {
    it.each([
        ['/admin/comments', 'Comments'],
        ['/admin', 'Dashboard'],
        ['/admin/comments/1', null],
    ])(
        'is the label of the item that a slow visit to %s goes to, and the page is focused as it lands',
        async (to, label) => {
            const { page } = renderLayout('/admin/categories');
            const visit = {
                id: 'visit-1',
                url: new URL(to, location.href),
                method: 'get',
                only: [],
                except: [],
                reset: [],
            };
            act(() => {
                document.dispatchEvent(new CustomEvent('inertia:before', { detail: { visit } }));
            });
            await waitFor(() => expect(document.querySelector('[aria-busy="true"]')).toBeTruthy());
            expect(screen.queryByRole('heading', { level: 1 })?.textContent ?? null).toBe(label);
            act(() => {
                document.dispatchEvent(new CustomEvent('inertia:navigate', { detail: { type: 'visit', page } }));
            });
            act(() => {
                document.dispatchEvent(new CustomEvent('inertia:finish', { detail: { visit } }));
            });
            expect(document.activeElement).toBe(screen.getByRole('heading', { level: 1 }));
        },
    );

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

    it('marks the item of a visit from the click until it lands or fails', async () => {
        renderLayout('/admin/posts');
        const nav = screen.getByRole('navigation', { name: 'Navigation' });
        const current = () => nav.querySelector('[aria-current="page"]')?.textContent;
        const visit = { id: 'visit-1', url: new URL('/admin/categories', location.href), method: 'get' };
        const detail = { visit: { ...visit, only: [], except: [], reset: [] } };
        expect(current()).toContain('Posts');
        await act(async () => void document.dispatchEvent(new CustomEvent('inertia:before', { detail })));
        expect(current()).toContain('Categories');
        act(() => void document.dispatchEvent(new CustomEvent('inertia:finish', { detail })));
        expect(current()).toContain('Posts');
    });

    it('is a landmark that holds the navigation and that its toggle controls', () => {
        renderLayout('/admin/posts');
        const sidebar = screen.getByRole('complementary', { name: 'Sidebar' });
        expect(within(sidebar).getByRole('navigation', { name: 'Navigation' })).toBeTruthy();
        const toggle = within(screen.getByRole('banner')).getByRole('button', { name: 'Toggle sidebar' });
        expect(toggle.getAttribute('aria-controls')).toBe(sidebar.id);
        expect(toggle.className.split(' ')).toContain('aria-expanded:bg-transparent');
        expect(toggle.className.split(' ')).not.toContain('aria-expanded:bg-muted');
    });

    it('heads the navigation with the tenant menu of a panel with tenants, after the brand', async () => {
        renderLayout(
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

    it("holds the tenant menu's place, as high as its trigger, while its code loads (UX-062)", () => {
        render(
            <>
                <TenantMenuPlaceholder placement="sidebar" />
                <TenantMenuPlaceholder placement="topbar" />
            </>,
        );
        const [sidebar, topbar] = document.querySelectorAll('[data-slot="skeleton"]');
        expect(sidebar.className).toMatch(/(^|\s)h-12(\s|$)/);
        expect(sidebar.className, "on the sidebar's next step, which the sidebar's own tone would hide").toContain(
            'bg-sidebar-accent',
        );
        expect(topbar.className).toMatch(/(^|\s)h-10(\s|$)/);
    });

    it('draws an icon on every item, in groups too, and none on a child, which lines up with its parent', async () => {
        const { container } = renderLayout('/admin/posts', {
            navigation: newsroom().map((group) => ({ ...group, icon: 'newspaper' })),
        });
        const nav = screen.getByRole('navigation', { name: 'Navigation' });
        for (const name of ['Dashboard', 'Posts', 'Comments']) {
            await vi.waitFor(() => expect(within(nav).getByRole('link', { name }).querySelector('svg')).not.toBeNull());
        }
        expect(within(nav).getByRole('link', { name: 'Categories' }).querySelector('svg')).toBeNull();
        const sub = container.querySelector<HTMLElement>('[data-sidebar="menu-sub"]')!;
        expect(sub.className).toMatch(/(^|\s)border-s-0(\s|$)/);
        expect(sub.className).not.toMatch(/(^|\s)border-s(\s|$)/);
    });

    it('marks the Dashboard while its filters are in the address', () => {
        renderLayout('/admin?range=30d');
        const nav = screen.getByRole('navigation', { name: 'Navigation' });
        expect(within(nav).getByRole('link', { name: 'Dashboard' }).getAttribute('aria-current')).toBe('page');
    });

    it('opens a collapsed group that holds the current page, until the user closes it there', () => {
        renderLayout('/admin/comments', {
            navigation: newsroom().map((group) => ({ ...group, collapsible: true, collapsed: true })),
        });
        const nav = screen.getByRole('navigation', { name: 'Navigation' });
        const toggle = within(nav).getByRole('button', { name: 'Newsroom' });
        expect(toggle.getAttribute('aria-expanded')).toBe('true');
        expect(
            within(nav)
                .getByRole('link', { name: /^Comments/ })
                .getAttribute('aria-current'),
        ).toBe('page');
        fireEvent.click(toggle);
        expect(toggle.getAttribute('aria-expanded')).toBe('false');
        cleanup();

        renderLayout('/admin/tags', {
            navigation: newsroom().map((group) => ({ ...group, collapsible: true, collapsed: true })),
        });
        expect(
            within(screen.getByRole('navigation', { name: 'Navigation' }))
                .getByRole('button', { name: 'Newsroom' })
                .getAttribute('aria-expanded'),
            'a group without the current page keeps its state',
        ).toBe('false');
    });

    it("heads a group with its label alone, in the sidebar's muted tone", () => {
        const { container } = renderLayout('/admin/posts', {
            navigation: newsroom().map((group) => ({ ...group, icon: 'newspaper', collapsible: true })),
        });
        const label = container.querySelector<HTMLElement>('[data-sidebar="group-label"]')!;
        expect(label.textContent).toBe('Newsroom');
        const icons = label.querySelectorAll('svg');
        expect(icons, 'its chevron alone').toHaveLength(1);
        expect(icons[0].classList.contains('lucide-chevron-right')).toBe(true);
        expect(label.className).toContain('text-sidebar-foreground/70');
        expect(label.className).not.toContain('text-sidebar-foreground/70');
    });

    it('draws a count as plain tabular text, tinted only by a status colour', () => {
        const { container } = renderLayout('/admin/posts', {}, null, {
            navigationBadges: {
                '/admin/posts': { label: '12' },
                '/admin/comments': { label: '4', color: 'warning', tooltip: 'Comments awaiting review' },
            },
        });
        const [posts, comments] = container.querySelectorAll<HTMLElement>('[data-sidebar="menu-badge"]');
        for (const count of [posts, comments]) expect(count.className).toContain('tabular-nums');
        expect(posts.innerHTML).toBe('12');
        expect(posts.className).toContain('text-sidebar-foreground/70');
        expect(posts.className).not.toContain('primary');
        expect(comments.className).toContain('text-(--tone-text) color-warning');
        const label = comments.firstElementChild!;
        expect(label.className).toBe('pointer-events-auto');
        expect(label.textContent).toBe('4Comments awaiting review');
        const link = screen.getByRole('link', { name: 'Comments' });
        expect(link.getAttribute('aria-describedby')).toBe(comments.id);
    });

    // P72: the warning's solid is a fill beside its label, 1.9:1 on the rail, where the dot is the only cue (WCAG 1.4.11).
    it("dots a count on the rail in a tone that holds 3:1 on it, and a group's menu in its most urgent count's", () => {
        const badges = {
            '/admin/posts': { label: '12' },
            '/admin/categories': { label: '2', color: 'danger' },
            '/admin/comments': { label: '4', color: 'warning' },
        };
        const dots = (container: HTMLElement) =>
            [...container.querySelectorAll<HTMLElement>('span[aria-hidden="true"].size-2')].map((dot) => dot.className);
        const flat = renderLayout('/admin/posts', { sidebar: { isCollapsed: true } } as Partial<Panel>, null, {
            navigationBadges: badges,
        });
        const [posts, comments] = dots(flat.container);
        for (const dot of [posts, comments]) expect(dot).toContain('bg-current');
        expect(posts).toContain('text-sidebar-foreground/70');
        expect(`${posts} ${comments}`).not.toContain('bg-primary');
        expect(comments).toContain('text-(--tone-text) color-warning');
        // The rail takes the inset tone (`tokens.test.ts`).
        for (const tone of ['sidebar-muted', 'warning-text']) {
            const held = contrast.rules.some(
                (rule) =>
                    rule.ratio >= 3 &&
                    !('opacity' in rule) &&
                    !('modes' in rule) &&
                    rule.pairs.some(([fore, back]) => fore === tone && (back === 'sidebar' || back === 'inset')),
            );
            expect(held, `${tone} on the rail`).toBe(true);
        }
        cleanup();

        const menu = renderLayout(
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

describe("the page's name in the top bar", () => {
    let report: (entry: object) => void;

    beforeEach(() => {
        vi.stubGlobal(
            'IntersectionObserver',
            class {
                observe = vi.fn();
                disconnect = vi.fn();
                constructor(callback: IntersectionObserverCallback) {
                    report = (entry) => act(() => callback([entry as IntersectionObserverEntry], this as never));
                }
            },
        );
    });

    afterEach(() => vi.unstubAllGlobals());

    const inBar = () => within(screen.getByRole('banner')).queryByText('Categories', { selector: '[aria-hidden]' });
    const above = { isIntersecting: false, boundingClientRect: { height: 28, top: -40 } };

    it('shows without its sidebar once the heading has scrolled under the bar, and is no second heading', () => {
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        renderLayout('/admin/categories', {}, null, {}, []);
        expect(inBar()).toBeNull();
        report({ isIntersecting: false, boundingClientRect: { height: 28, top: 900 } });
        expect(inBar(), 'the heading is further down').toBeNull();
        report({ isIntersecting: false, boundingClientRect: { height: 0, top: 0 } });
        expect(inBar(), 'a slow visit hides it').toBeNull();
        report(above);
        expect(inBar()).toBeTruthy();
        expect(screen.getAllByRole('heading', { level: 1 })).toHaveLength(1);
        report({ isIntersecting: true, boundingClientRect: { height: 28, top: 80 } });
        expect(inBar()).toBeNull();
    });

    it('stays out beside the open sidebar, whose item names the page', () => {
        renderLayout('/admin/categories', {}, null, {}, []);
        report(above);
        expect(inBar()).toBeNull();
    });
});

describe('the sidebar beside a docked side panel', () => {
    const state = () => screen.getByRole('complementary', { name: 'Sidebar' }).getAttribute('data-halogen-state');
    const press = (name: string) => fireEvent.click(screen.getByRole('button', { name }));
    const toggle = () =>
        fireEvent.click(within(screen.getByRole('banner')).getByRole('button', { name: 'Toggle sidebar' }));
    const panel = { assistant: { conversationsUrl: '/admin/assistant/conversations' } } as Partial<Panel>;

    it('collapses to its rail on a narrow window, and comes back as the user left it', () => {
        renderLayout('/admin/posts', panel, member);
        press('Open the assistant');
        expect(state()).toBe('collapsed');
        press('Close');
        expect(state()).toBe('expanded');
        press('Open the assistant');
        toggle();
        expect(state(), 'the user opens it all the same').toBe('expanded');
        toggle();
        press('Close');
        expect(state(), 'and what they chose stays').toBe('collapsed');
        document.cookie = 'sidebar_state=; max-age=0; path=/';
    });

    it('stays open on a window with room for both', () => {
        vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(1440);
        renderLayout('/admin/posts', panel, member);
        press('Open the assistant');
        expect(state()).toBe('expanded');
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
        const trigger = await within(screen.getByRole('banner')).findByRole('button', { name: /The Anvil/ });
        expect(trigger.querySelector('[data-slot="avatar"]')).toBeNull();
        expect(trigger.className, "as high as its placeholder's h-10").toMatch(/(^|\s)h-10(\s|$)/);
    });

    it('heads the content with the breadcrumbs after the sidebar toggle', () => {
        renderLayout('/admin/categories/1/edit', { withoutTopbar: true });
        expect(screen.queryByRole('banner')).toBeNull();
        const crumbs = screen.getByRole('navigation', { name: 'Breadcrumb' });
        const heading = screen.getByRole('heading', { name: 'Categories' });
        expect(crumbs.compareDocumentPosition(heading) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        expect(screen.getByRole('button', { name: 'Toggle sidebar', expanded: true })).toBeTruthy();
    });

    it('heads the content with the breadcrumbs alone without either', () => {
        renderLayout('/admin/categories/1/edit', { withoutNavigation: true, withoutTopbar: true });
        expect(screen.getByRole('navigation', { name: 'Breadcrumb' })).toBeTruthy();
        expect(screen.queryByRole('button', { name: 'Toggle sidebar' })).toBeNull();
    });
});

describe('the topbar (U9)', () => {
    it("holds the toggle, the breadcrumbs, the search field and the user's avatar last, and the sidebar only the navigation", () => {
        renderLayout('/admin/categories/1/edit', { userMenu: {} }, member);
        const banner = screen.getByRole('banner');
        const order = [
            within(banner).getByRole('button', { name: 'Toggle sidebar' }),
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

    // P72: on a phone the search is an icon as large as the avatar, and a coarse pointer's target is its hit area.
    it('keeps the search field as large as the avatar below md, with its target in its hit area', () => {
        renderLayout('/admin/posts', { userMenu: {} }, member);
        const search = within(screen.getByRole('banner')).getByRole('button', { name: 'Search' }).classList;
        expect([...search]).toEqual(expect.arrayContaining(['max-md:size-8', 'relative', 'hit-area']));
        expect(search).not.toContain('max-md:size-8');
        // Without the field's box there, as the bell beside it has none.
        expect([...search]).toEqual(
            expect.arrayContaining([
                'max-md:border-transparent',
                'max-md:bg-transparent',
                'max-md:dark:border-transparent',
            ]),
        );
    });

    it('divides the toggle from the breadcrumbs, and from nothing when none follow it', () => {
        const divider = () => screen.getByRole('banner').querySelector<HTMLElement>('[data-slot="separator"]');
        const { unmount } = renderLayout('/admin/categories/1/edit');
        const crumbs = within(screen.getByRole('banner')).getByRole('navigation', { name: 'Breadcrumb' });
        expect(divider()!.compareDocumentPosition(crumbs) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        expect(divider()!.className, 'whose link back takes its room on a phone').toContain('max-sm:hidden');
        unmount();

        renderLayout('/admin/categories/1/edit', { withoutBreadcrumbs: true });
        expect(within(screen.getByRole('banner')).getByRole('button', { name: 'Toggle sidebar' })).toBeTruthy();
        expect(divider()).toBeNull();
    });

    it("links a phone back up one level, to the record above a record's page, named by its title alone", () => {
        renderLayout('/admin/posts/1/comments', { userMenu: {} }, member, {}, [
            { title: 'Posts', href: '/admin/posts' },
            { title: 'Rust 1.92 in practice', href: '/admin/posts/1' },
            { title: 'Comments' },
        ]);
        const back = within(screen.getByRole('banner')).getByRole('link', { name: 'Back to Rust 1.92 in practice' });
        expect(back.getAttribute('href')).toBe('/admin/posts/1');
        expect(back.textContent).toBe('Rust 1.92 in practice');
        cleanup();

        renderLayout('/admin/posts/1', { userMenu: {} }, member, {}, [
            { title: 'Posts', href: '/admin/posts' },
            { title: 'Rust 1.92 in practice' },
            { title: 'View' },
        ]);
        const list = within(screen.getByRole('banner')).getByRole('link', { name: 'Back to Posts' });
        expect(list.getAttribute('href')).toBe('/admin/posts');
    });

    it('names the record of a page of its own above the heading on a phone, and not twice', () => {
        const crumbs = [
            { title: 'Posts', href: '/admin/posts' },
            { title: 'Rust 1.92 in practice', href: '/admin/posts/1' },
        ];
        const subNavigation = ['', '/edit', '/comments'].map((page) => ({ url: `/admin/posts/1${page}` }));
        const named = () => document.querySelector('h1')!.parentElement!.querySelector('p');
        renderLayout('/admin/posts/1/comments', {}, null, { subNavigation }, [...crumbs, { title: 'Comments' }]);
        expect(named()?.textContent).toBe('Rust 1.92 in practice');
        expect(named()?.className).toContain('sm:hidden');
        cleanup();

        crumbs[1].title = 'Categories';
        renderLayout('/admin/posts/1/edit', {}, null, { subNavigation }, [...crumbs, { title: 'Edit' }]);
        expect(named(), 'whose heading names it').toBeNull();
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
        expect(avatar?.className).toContain('after:rounded-full');
        expect(avatar?.className).not.toContain('rounded-lg');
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

describe("the environment's indicator", () => {
    const environment = { label: 'Staging', color: 'warning' } as const;
    const line = () => document.querySelector('[data-halogen-environment="line"]');
    const badge = () => screen.getByText('Environment: Staging').closest('[data-halogen-environment="badge"]');

    it('draws nothing in a panel that marks none', () => {
        renderLayout('/admin/posts');
        expect(document.querySelector('[data-halogen-environment]')).toBeNull();
    });

    it('heads the window with a line, and names the environment before the search field', () => {
        renderLayout('/admin/posts', { environment });
        expect(line()?.getAttribute('aria-hidden')).toBe('true');
        expect(line()?.getAttribute('data-halogen-color')).toBe('warning');
        expect(badge()?.querySelector('[data-halogen-badge]')?.getAttribute('data-halogen-color')).toBe('warning');
        const search = within(screen.getByRole('banner')).getByRole('button', { name: 'Search' });
        expect(badge()!.compareDocumentPosition(search) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    });

    it("leaves a phone's top bar to the page's name, and its words to a screen reader", () => {
        renderLayout('/admin/posts', { environment });
        expect(badge()?.querySelector('[data-halogen-badge]')?.closest('.max-sm\\:hidden')).toBeTruthy();
        expect(screen.getByText('Environment: Staging').closest('.max-sm\\:hidden')).toBeNull();
    });

    it("names it in the breadcrumbs' row of a panel without the topbar", () => {
        renderLayout('/admin/categories/1/edit', { environment, withoutTopbar: true });
        const crumbs = screen.getByRole('navigation', { name: 'Breadcrumb' });
        expect(badge()?.parentElement).toBe(crumbs.parentElement);
        expect(line()).toBeTruthy();
    });

    it('marks a guest page too, beside the brand', () => {
        renderLayout('/admin/login', { environment });
        cleanup();
        render(
            <AuthLayout title="Log in">
                <p>Form</p>
            </AuthLayout>,
        );
        expect(line()).toBeTruthy();
        expect(badge()?.parentElement?.textContent).toContain('The Forge');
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
        expect(screen.getByRole('button', { name: 'Toggle sidebar', expanded: false })).toBeTruthy();
    });
});

function windowWidth(px: number) {
    vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(px);
}

describe("the sidebar's breakpoint", () => {
    it('opens over the page below lg unless the panel sets it, from the toggle that it then names', async () => {
        windowWidth(900);
        renderLayout('/admin/posts');
        expect(screen.queryByRole('complementary', { name: 'Sidebar' })).toBeNull();
        const toggle = within(screen.getByRole('banner')).getByRole('button', { name: 'Toggle sidebar' });
        expect(toggle.getAttribute('aria-expanded')).toBe('false');
        expect(toggle.hasAttribute('aria-controls')).toBe(false);
        fireEvent.click(toggle);
        const sheet = await screen.findByRole('dialog', { name: 'Sidebar' });
        expect(within(sheet).getByRole('navigation', { name: 'Navigation' })).toBeTruthy();
        expect(toggle.getAttribute('aria-expanded')).toBe('true');
    });

    it('opens and closes over the page from its shortcut, except where an editor takes the key', async () => {
        windowWidth(900);
        renderLayout('/admin/posts');
        const toggle = within(screen.getByRole('banner')).getByRole('button', { name: 'Toggle sidebar' });
        const content = screen.getByText('Content');
        content.addEventListener('keydown', (event) => event.preventDefault(), { once: true });
        fireEvent.keyDown(content, { key: 'b', ctrlKey: true });
        expect(toggle.getAttribute('aria-expanded')).toBe('false');
        fireEvent.keyDown(content, { key: 'b', ctrlKey: true });
        await screen.findByRole('dialog', { name: 'Sidebar' });
        expect(toggle.getAttribute('aria-expanded')).toBe('true');
        fireEvent.keyDown(document.body, { key: 'b', metaKey: true });
        await vi.waitFor(() => expect(toggle.getAttribute('aria-expanded')).toBe('false'));
        // The docked sidebar keeps its state for a wider window.
        expect(document.cookie).not.toContain('sidebar_state');
    });

    it('docks from the breakpoint that the panel sets', () => {
        windowWidth(900);
        renderLayout('/admin/posts', { sidebar: { breakpoint: 'md' } });
        expect(screen.getByRole('complementary', { name: 'Sidebar' })).toBeTruthy();
        expect(screen.queryByRole('dialog')).toBeNull();
    });

    it('closes over the page as a visit to another page starts, so that the tap shows that page', async () => {
        windowWidth(390);
        renderLayout('/admin/posts');
        const toggle = within(screen.getByRole('banner')).getByRole('button', { name: 'Toggle sidebar' });
        fireEvent.click(toggle);
        await screen.findByRole('dialog', { name: 'Sidebar' });
        const visit = {
            method: 'get',
            url: new URL('/admin/screens', window.location.href),
            only: [],
            except: [],
            reset: [],
            async: false,
            prefetch: false,
            component: null,
        };
        act(
            () =>
                void document.dispatchEvent(new CustomEvent('inertia:before', { detail: { visit }, cancelable: true })),
        );
        await vi.waitFor(() => expect(toggle.getAttribute('aria-expanded')).toBe('false'));
    });

    it('keeps a sidebar that never collapses off the page on a phone, and opens and closes it from its toggle', async () => {
        windowWidth(390);
        renderLayout('/admin/posts', { sidebar: { collapsible: 'none' } });
        expect(screen.queryByRole('complementary', { name: 'Sidebar' })).toBeNull();
        expect(screen.queryByRole('navigation', { name: 'Navigation' })).toBeNull();
        const toggle = within(screen.getByRole('banner')).getByRole('button', { name: 'Toggle sidebar' });
        fireEvent.click(toggle);
        const sheet = await screen.findByRole('dialog', { name: 'Sidebar' });
        expect(within(sheet).getByRole('link', { name: 'Posts' })).toBeTruthy();
        fireEvent.click(within(sheet).getByRole('button', { name: 'Close' }));
        await vi.waitFor(() => expect(toggle.getAttribute('aria-expanded')).toBe('false'));
    });
});
