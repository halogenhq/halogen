// @vitest-environment jsdom
import type { NavigationGroup, Panel } from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { cleanup, screen, within } from '@testing-library/svelte';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import AppLayout from '@/layouts/app-layout.svelte';
import { english } from '@/test/catalog';
import { html } from '@/test/events';
import { page } from '@/test/page.svelte';
import { render } from '@/test/render';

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
                    activePattern: '/admin/comments*',
                },
            ],
        },
    ];
}

const breadcrumbs = [{ title: 'Categories', href: '/admin/categories' }, { title: 'Edit' }];

function renderLayout(url: string, panel: Partial<Panel> = {}, props: Record<string, unknown> = {}) {
    page.url = url;
    page.props = {
        errors: {},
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
        auth: { user: null },
    } as never;
    return render(AppLayout, { title: 'Categories', breadcrumbs, children: html('<p>Content</p>') });
}

beforeEach(() => {
    vi.spyOn(router, 'prefetch').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('the sidebar', () => {
    it('tints a count only by a status colour', () => {
        const { container } = renderLayout(
            '/admin/posts',
            {},
            {
                navigationBadges: {
                    '/admin/posts': { label: '12' },
                    '/admin/comments': { label: '4', color: 'warning', tooltip: 'Comments awaiting review' },
                },
            },
        );
        const [posts, comments] = container.querySelectorAll<HTMLElement>('[data-sidebar="menu-badge"]');
        expect(posts.textContent).toBe('12');
        expect(posts.childElementCount).toBe(0);
        expect(comments.className).toContain('text-(--tone-text) color-warning');
        const label = comments.firstElementChild!;
        expect(label.textContent).toBe('4Comments awaiting review');
        const link = screen.getByRole('link', { name: 'Comments' });
        expect(link.getAttribute('aria-describedby')).toBe(comments.id);
    });

    it("dots a count on the rail in its tone, and a group's menu in its most urgent count's", () => {
        const badges = {
            '/admin/posts': { label: '12' },
            '/admin/categories': { label: '2', color: 'danger' },
            '/admin/comments': { label: '4', color: 'warning' },
        };
        const dots = (container: HTMLElement) =>
            [...container.querySelectorAll<HTMLElement>('span[aria-hidden="true"].size-2')].map((dot) => dot.className);
        const flat = renderLayout('/admin/posts', { sidebar: { isCollapsed: true } } as Partial<Panel>, {
            navigationBadges: badges,
        });
        const [posts, comments] = dots(flat.container);
        for (const dot of [posts, comments]) expect(dot).toContain('bg-current');
        expect(`${posts} ${comments}`).not.toContain('bg-primary');
        expect(comments).toContain('text-(--tone-text) color-warning');
        cleanup();

        const menu = renderLayout(
            '/admin/posts',
            {
                sidebar: { isCollapsed: true },
                navigation: newsroom().map((group) => ({ ...group, icon: 'newspaper' })),
            } as Partial<Panel>,
            { navigationBadges: badges },
        );
        const [group] = dots(menu.container);
        expect(dots(menu.container)).toHaveLength(1);
        expect(group).toContain('text-(--tone-text) color-danger');
    });
});

describe('the topbar (U9)', () => {
    it('divides the toggle from the breadcrumbs, and from nothing when none follow it', () => {
        const divider = () => screen.getByRole('banner').querySelector<HTMLElement>('[data-slot="separator"]');
        const { unmount } = renderLayout('/admin/categories/1/edit');
        const crumbs = within(screen.getByRole('banner')).getByRole('navigation', { name: 'Breadcrumb' });
        expect(divider()!.compareDocumentPosition(crumbs) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        unmount();

        renderLayout('/admin/categories/1/edit', { withoutBreadcrumbs: true });
        expect(within(screen.getByRole('banner')).getByRole('button', { name: 'Toggle sidebar' })).toBeTruthy();
        expect(divider()).toBeNull();
    });
});

describe("the environment's indicator", () => {
    const environment = { label: 'Staging', color: 'warning' } as const;
    const badge = () => screen.getByText('Environment: Staging').closest('[data-halogen-environment="badge"]');

    it("leaves a phone's top bar to the page's name, and its words to a screen reader", () => {
        renderLayout('/admin/posts', { environment });
        expect(badge()?.querySelector('[data-halogen-badge]')?.closest('.max-sm\\:hidden')).toBeTruthy();
        expect(screen.getByText('Environment: Staging').closest('.max-sm\\:hidden')).toBeNull();
    });
});

describe('what the layout draws of its props', () => {
    it('draws the heading in place of the title, the description and the actions', () => {
        renderLayout('/admin/posts');
        cleanup();
        const actions = html('<button>New post</button>');
        const children = html('<p>Content</p>');
        render(AppLayout, { title: 'Edit Rust', heading: 'Rust', description: 'A draft', actions, children });
        expect(screen.getByRole('heading', { level: 1, name: 'Rust' })).toBeTruthy();
        expect(screen.getByText('A draft')).toBeTruthy();
        expect(screen.getByRole('button', { name: 'New post' })).toBeTruthy();
        expect(document.title).toBe('Edit Rust · The Forge');
    });
});
