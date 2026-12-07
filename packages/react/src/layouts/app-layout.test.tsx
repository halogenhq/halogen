// @vitest-environment jsdom
import type { NavigationGroup, Panel } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { checkPattern } from '@ui-sdk/core/testing';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../../crates/halogen/resources/lang/en.json';
import AppLayout from '@/layouts/app-layout';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: vi.fn(),
    // The document's title is the app's, which the layout renders none of without one.
    Head: () => null,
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

function renderLayout(url: string, panel: Partial<Panel> = {}) {
    vi.mocked(usePage).mockReturnValue({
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
            auth: { user: null },
            translations,
        },
    } as unknown as ReturnType<typeof usePage>);
    return render(
        <AppLayout
            title="Categories"
            breadcrumbs={[{ title: 'Categories', href: '/admin/categories' }, { title: 'Edit' }]}
        >
            <p>Content</p>
        </AppLayout>,
    );
}

beforeEach(() => {
    vi.spyOn(router, 'prefetch').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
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

    it('heads the content with the breadcrumbs after the sidebar toggle', () => {
        renderLayout('/admin/categories/1/edit', { withoutTopbar: true });
        expect(screen.queryByRole('banner')).toBeNull();
        const crumbs = screen.getByRole('navigation', { name: 'Breadcrumb' });
        const heading = screen.getByRole('heading', { name: 'Categories' });
        expect(crumbs.compareDocumentPosition(heading) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
        expect(screen.getByRole('button', { name: 'Toggle Sidebar', expanded: true })).toBeTruthy();
    });
});
