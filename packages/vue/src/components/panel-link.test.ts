// @vitest-environment jsdom
import { rememberQuery, type Panel } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { fireEvent, screen } from '@testing-library/vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h, nextTick } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import { after } from '@/test/after';
import PanelLink from '@/components/panel-link.vue';
import { PageBreadcrumbs } from '@/components/shell/app-sidebar-header';
import { NavMain } from '@/components/shell/nav-main';
import TopNavigation from '@/components/shell/top-navigation/top-navigation.vue';
import SubNavigation from '@/components/sub-navigation.vue';
import { SidebarProvider } from '@/components/ui/sidebar';
import { english } from '@/test/catalog';

const posts = { label: 'Posts', url: '/admin/posts', activePattern: '/admin/posts*' };

const owner = { auth: { user: { id: 7 } } };

const sidebar = async () => await render(() => h(SidebarProvider, null, () => h(NavMain)));

const address = (name: string) => screen.getByRole('link', { name }).getAttribute('href');

beforeEach(() => {
    const panel = { locale: 'en', catalogUrl: english, path: '/admin', navigation: [{ items: [posts] }] };
    showPage('/admin/tags', { panel, ...owner });
    vi.spyOn(router, 'visit').mockImplementation(() => {});
    vi.spyOn(router, 'prefetch').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    localStorage.clear();
    if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
    vi.useRealTimers();
    vi.restoreAllMocks();
});

describe("the panel's links to a list that the user left with a query", () => {
    it('visit and prefetch that query at once', async () => {
        vi.useFakeTimers();
        rememberQuery('list', owner, '/admin/posts', 'search=rust');
        await sidebar();
        const link = screen.getByRole('link', { name: 'Posts' });
        await fireEvent.mouseEnter(link);
        await after(() => void vi.runAllTimers());
        expect(vi.mocked(router.prefetch).mock.calls.map(([url]) => url)).toEqual(['/admin/posts?search=rust']);
        await fireEvent.click(link);
        expect(vi.mocked(router.visit).mock.calls.map(([url]) => url)).toEqual(['/admin/posts?search=rust']);
    });

    it('carry it in the top navigation, the breadcrumbs and the sub-navigation', async () => {
        rememberQuery('list', owner, '/admin/posts', 'search=rust');
        await render(() => h(TopNavigation));
        expect(address('Posts')).toBe('/admin/posts?search=rust');
        cleanup();

        await render(() =>
            h(PageBreadcrumbs, {
                title: 'Edit',
                breadcrumbs: [{ title: 'Posts', href: '/admin/posts' }, { title: 'Edit' }],
            }),
        );
        expect(address('Posts')).toBe('/admin/posts?search=rust');
        expect(address('Back to Posts')).toBe('/admin/posts?search=rust');
        cleanup();

        await render(() => h(SubNavigation, { items: [posts] }, () => 'The tags'));
        expect(screen.getByRole('tab', { name: 'Posts' }).getAttribute('href')).toBe('/admin/posts?search=rust');
    });

    it('follow the list as its filters change and clear, in this tab and in another', async () => {
        await sidebar();
        expect(address('Posts')).toBe('/admin/posts');
        await after(() => rememberQuery('list', owner, '/admin/posts', 'search=rust'));
        expect(address('Posts')).toBe('/admin/posts?search=rust');
        await after(() => rememberQuery('list', owner, '/admin/posts', ''));
        expect(address('Posts')).toBe('/admin/posts');

        // The browser tells a tab only of what the others store.
        localStorage.setItem('halogen:list:7:/admin/posts', 'tab=drafts');
        await after(() => void window.dispatchEvent(new StorageEvent('storage')));
        expect(address('Posts')).toBe('/admin/posts?tab=drafts');
    });

    it("leave out the query of another tenant's list", async () => {
        const panelOf = (tenant: string) =>
            ({ path: '/admin', tenant: { url: `https://${tenant}.example.com` } }) as Panel;
        const under = (panel: Panel) => showPage('/admin/tags', { panel, ...owner });
        const [forge, anvil] = [panelOf('forge'), panelOf('anvil')];
        rememberQuery('list', { ...owner, panel: forge }, '/admin/posts', 'search=rust');
        under(forge);
        await render(() => h(PanelLink, { href: '/admin/posts' }, () => 'Posts'));
        expect(address('Posts')).toBe('/admin/posts?search=rust');
        under(anvil);
        await nextTick();
        expect(address('Posts')).toBe('/admin/posts');
    });
});
