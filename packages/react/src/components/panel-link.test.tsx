// @vitest-environment jsdom
import { rememberQuery, type Panel } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { PanelLink } from '@/components/panel-link';
import { PageBreadcrumbs } from '@/components/shell/app-sidebar-header';
import { NavMain } from '@/components/shell/nav-main';
import { TopNavigation } from '@/components/shell/top-navigation';
import { SubNavigation } from '@/components/sub-navigation';
import { SidebarProvider } from '@/components/ui/sidebar';
import { PanelContext } from '@/lib/panel-context';
import { english } from '@/test/catalog';

const posts = { label: 'Posts', url: '/admin/posts', activePattern: '/admin/posts*' };

const owner = { auth: { user: { id: 7 } } };

const sidebar = () =>
    render(
        <SidebarProvider>
            <NavMain />
        </SidebarProvider>,
    );

const address = (name: string) => screen.getByRole('link', { name }).getAttribute('href');

beforeEach(() => {
    const panel = { locale: 'en', catalogUrl: english, path: '/admin', navigation: [{ items: [posts] }] };
    vi.mocked(usePage).mockReturnValue({
        url: '/admin/tags',
        props: { panel, ...owner },
    } as unknown as ReturnType<typeof usePage>);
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
    it('visit and prefetch that query at once', () => {
        vi.useFakeTimers();
        rememberQuery('list', owner, '/admin/posts', 'search=rust');
        sidebar();
        const link = screen.getByRole('link', { name: 'Posts' });
        fireEvent.mouseEnter(link);
        act(() => void vi.runAllTimers());
        expect(vi.mocked(router.prefetch).mock.calls.map(([url]) => url)).toEqual(['/admin/posts?search=rust']);
        fireEvent.click(link);
        expect(vi.mocked(router.visit).mock.calls.map(([url]) => url)).toEqual(['/admin/posts?search=rust']);
    });

    it('carry it in the top navigation, the breadcrumbs and the sub-navigation', () => {
        rememberQuery('list', owner, '/admin/posts', 'search=rust');
        render(<TopNavigation />);
        expect(address('Posts')).toBe('/admin/posts?search=rust');
        cleanup();

        render(
            <PageBreadcrumbs
                title="Edit"
                breadcrumbs={[{ title: 'Posts', href: '/admin/posts' }, { title: 'Edit' }]}
            />,
        );
        expect(address('Posts')).toBe('/admin/posts?search=rust');
        expect(address('Back to Posts')).toBe('/admin/posts?search=rust');
        cleanup();

        render(<SubNavigation items={[posts]}>The tags</SubNavigation>);
        expect(screen.getByRole('tab', { name: 'Posts' }).getAttribute('href')).toBe('/admin/posts?search=rust');
    });

    it('follow the list as its filters change and clear, in this tab and in another', () => {
        sidebar();
        expect(address('Posts')).toBe('/admin/posts');
        act(() => rememberQuery('list', owner, '/admin/posts', 'search=rust'));
        expect(address('Posts')).toBe('/admin/posts?search=rust');
        act(() => rememberQuery('list', owner, '/admin/posts', ''));
        expect(address('Posts')).toBe('/admin/posts');

        // The browser tells a tab only of what the others store.
        localStorage.setItem('halogen:list:7:/admin/posts', 'tab=drafts');
        act(() => void window.dispatchEvent(new StorageEvent('storage')));
        expect(address('Posts')).toBe('/admin/posts?tab=drafts');
    });

    it("leave out the query of another tenant's list", () => {
        const panelOf = (tenant: string) =>
            ({ path: '/admin', tenant: { url: `https://${tenant}.example.com` } }) as Panel;
        const under = (panel: Panel) => (
            <PanelContext value={panel}>
                <PanelLink href="/admin/posts">Posts</PanelLink>
            </PanelContext>
        );
        const [forge, anvil] = [panelOf('forge'), panelOf('anvil')];
        rememberQuery('list', { ...owner, panel: forge }, '/admin/posts', 'search=rust');
        const { rerender } = render(under(forge));
        expect(address('Posts')).toBe('/admin/posts?search=rust');
        rerender(under(anvil));
        expect(address('Posts')).toBe('/admin/posts');
    });
});
