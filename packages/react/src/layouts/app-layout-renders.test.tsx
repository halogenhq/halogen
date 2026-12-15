// @vitest-environment jsdom
import { router } from '@inertiajs/react';
import { cleanup, render, screen } from '@testing-library/react';
import type { ComponentType, ReactElement } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import AppLayout from '@/layouts/app-layout';
import { takeCommits } from '@/test/commits';
import { PageContext, reload, visit, type SharedPage } from '@/test/page';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: (await import('@/test/page')).usePage,
    Head: () => null,
}));
vi.unmock('@/lib/panel-context');

// Every link of the sidebar, its brand's and its user menu's included, draws through one of the two.
vi.mock('@/components/ui/sidebar', async (original) => {
    const actual = await original<typeof import('@/components/ui/sidebar')>();
    const { counted } = await import('@/test/commits');
    const link = (Part: ComponentType<any>) =>
        counted(Part, (props: { render?: ReactElement<{ href?: string }> }) => props.render?.props.href ?? 'menu');
    return {
        ...actual,
        SidebarMenuButton: link(actual.SidebarMenuButton),
        SidebarMenuSubButton: link(actual.SidebarMenuSubButton),
    };
});

const item = (label: string, children?: unknown[]) => {
    const url = `/admin/${label.toLowerCase()}`;
    return { label, url, activePattern: `${url}*`, children };
};

const page = {
    component: 'Halogen/Resources/Index',
    url: '/admin/posts',
    version: null,
    props: {
        panel: {
            path: '/admin',
            locale: 'en',
            formattingLocale: 'en',
            timezone: 'UTC',
            brandName: 'The Forge',
            loginField: 'email',
            sidebar: {},
            userMenu: { position: 'sidebar' },
            hasNavigationBadges: true,
            navigation: [
                { label: 'Newsroom', items: [item('Posts', [item('Categories')]), item('Comments'), item('Tags')] },
            ],
        },
        auth: { user: { id: 1, name: 'Linh Tran', email: 'linh@example.com' } },
        navigationBadges: { '/admin/posts': { label: '3' }, '/admin/comments': { label: '12' } },
        translations,
    },
} as unknown as SharedPage;

const on = (page: SharedPage) => (
    <PageContext value={page}>
        <AppLayout title="The desk" breadcrumbs={[{ title: 'The desk' }]}>
            <p>Content</p>
        </AppLayout>
    </PageContext>
);

beforeEach(() => {
    vi.spyOn(router, 'prefetch').mockImplementation(() => {});
    vi.spyOn(router, 'reload').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe("the shell's renders", () => {
    it('are the one item whose badge a badge response changes', () => {
        const { rerender } = render(on(page));
        expect(takeCommits()).toEqual(expect.arrayContaining(['/admin', '/admin/categories', '/admin/tags', 'menu']));
        rerender(
            on(
                reload(page, {
                    navigationBadges: { '/admin/posts': { label: '4' }, '/admin/comments': { label: '12' } },
                }),
            ),
        );
        expect(screen.getByRole('link', { name: 'Posts' }).getAttribute('aria-describedby')).toBeTruthy();
        expect(screen.getByText('4')).toBeTruthy();
        expect(takeCommits()).toEqual(['/admin/posts']);
    });

    it('are none on a visit to the same page, and the items it leaves and opens on another', () => {
        const { rerender } = render(on(page));
        takeCommits();
        rerender(on(visit(page)));
        expect(takeCommits()).toEqual([]);
        rerender(on(visit({ ...page, url: '/admin/tags' })));
        expect(screen.getByRole('link', { name: 'Tags' }).getAttribute('aria-current')).toBe('page');
        expect(takeCommits()).toEqual(['/admin/posts', '/admin/tags']);
    });
});
