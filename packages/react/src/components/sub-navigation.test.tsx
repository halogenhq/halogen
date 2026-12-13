// @vitest-environment jsdom
import type { NavigationBadge, SubNavigationItem, SubNavigationPosition } from '@halogenhq/core';
import { cleanup, render, screen, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import { SubNavigation } from '@/components/sub-navigation';

const layout = vi.hoisted(() => ({
    position: undefined as SubNavigationPosition | undefined,
    badges: undefined as Record<string, NavigationBadge> | undefined,
}));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => ({
        url: '/admin/posts/4/tags',
        props: {
            panel: { locale: 'en', subNavigationPosition: layout.position },
            subNavigationBadges: layout.badges,
            translations,
        },
    }),
}));

afterEach(() => {
    cleanup();
    layout.position = undefined;
    layout.badges = undefined;
});

const pages: SubNavigationItem[] = [
    { label: 'View', icon: 'eye', url: 'http://localhost/admin/posts/4' },
    { label: 'Comments', icon: 'message-square', url: 'http://localhost/admin/posts/4/comments' },
    { label: 'Tags', icon: 'tags', url: 'http://localhost/admin/posts/4/tags', isActive: true },
];

describe('SubNavigation', () => {
    it("links the record's pages beside the content and marks the open one", () => {
        render(
            <SubNavigation items={pages}>
                <p>The tags</p>
            </SubNavigation>,
        );
        const nav = screen.getByRole('navigation', { name: 'Pages' });
        const links = within(nav).getAllByRole('link');
        expect(links.map((link) => link.textContent)).toEqual(['View', 'Comments', 'Tags']);
        expect(links.map((link) => link.getAttribute('href'))).toEqual(pages.map((page) => page.url));
        expect(within(nav).getByRole('link', { current: 'page' }).textContent).toBe('Tags');
        expect(screen.getByText('The tags')).toBeTruthy();
    });

    it.each([
        [undefined, 'start', 'lg:flex-row'],
        ['end', 'end', 'lg:flex-row-reverse'],
        ['top', 'top', 'flex-col'],
    ] as const)('draws the links at the position %s that the panel sets', (set, position, frameClass) => {
        layout.position = set;
        render(
            <SubNavigation items={pages}>
                <p>The tags</p>
            </SubNavigation>,
        );
        const frame = screen.getByRole('navigation', { name: 'Pages' }).parentElement!;
        expect(frame.dataset.halogenSubNavigation).toBe(position);
        expect(frame.className).toContain(frameClass);
        expect(frame.className.includes('lg:flex-row'), 'a row above the content at the top').toBe(position !== 'top');
    });

    it('fades the edge of its row where links scroll out of view, and sizes its links as navigation items (UX-053, UX-055)', () => {
        vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockReturnValue(504);
        vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(358);
        render(
            <SubNavigation items={pages}>
                <p>The tags</p>
            </SubNavigation>,
        );
        const nav = screen.getByRole('navigation', { name: 'Pages' });
        const edges = nav.querySelector<HTMLElement>('[data-scrolled-end]');
        expect(edges?.hasAttribute('data-scrolled-start')).toBe(false);
        expect(edges?.className).toContain('data-[scrolled-end]:after:opacity-100');
        for (const link of within(nav).getAllByRole('link')) {
            expect(link.className).toMatch(/(^|\s)min-h-nav-item(\s|$)/);
            expect(link.className).toContain('focus-visible:ring-3');
        }
        vi.restoreAllMocks();
    });

    it("draws each member's badge once the page loads them", () => {
        const members: SubNavigationItem[] = [
            { label: 'Settings', icon: 'settings', url: 'http://localhost/admin/website/settings', isActive: true },
            { label: 'Redirects', icon: 'route', url: 'http://localhost/admin/website/redirects' },
        ];
        // A new element each time, as the page's new props render it: the mocked `usePage` subscribes to nothing.
        const page = () => (
            <SubNavigation items={members}>
                <p>The settings</p>
            </SubNavigation>
        );
        const { rerender } = render(page());
        const nav = screen.getByRole('navigation', { name: 'Pages' });
        expect(
            within(nav)
                .getAllByRole('link')
                .map((link) => link.textContent),
        ).toEqual(['Settings', 'Redirects']);

        layout.badges = { 'http://localhost/admin/website/redirects': { label: '4', color: 'danger' } };
        rerender(page());
        expect(
            within(nav)
                .getAllByRole('link')
                .map((link) => link.textContent),
        ).toEqual(['Settings', 'Redirects4']);
    });

    it('redraws the badges that a write reloads, and drops one whose count is gone', () => {
        const records: SubNavigationItem[] = [
            { label: 'View', icon: 'eye', url: 'http://localhost/admin/posts/4', isActive: true },
            { label: 'Comments', icon: 'message-square', url: 'http://localhost/admin/posts/4/comments' },
        ];
        const page = () => (
            <SubNavigation items={records}>
                <p>The post</p>
            </SubNavigation>
        );
        layout.badges = { 'http://localhost/admin/posts/4/comments': { label: '2', color: 'warning' } };
        const { rerender } = render(page());
        const nav = screen.getByRole('navigation', { name: 'Pages' });
        expect(
            within(nav)
                .getAllByRole('link')
                .map((link) => link.textContent),
        ).toEqual(['View', 'Comments2']);

        layout.badges = { 'http://localhost/admin/posts/4/comments': { label: '3', color: 'warning' } };
        rerender(page());
        expect(
            within(nav)
                .getAllByRole('link')
                .map((link) => link.textContent),
        ).toEqual(['View', 'Comments3']);

        layout.badges = {};
        rerender(page());
        expect(
            within(nav)
                .getAllByRole('link')
                .map((link) => link.textContent),
        ).toEqual(['View', 'Comments']);
    });

    it('shows the content alone on a page outside a record', () => {
        render(
            <SubNavigation items={undefined}>
                <p>The list</p>
            </SubNavigation>,
        );
        expect(screen.queryByRole('navigation')).toBeNull();
        expect(screen.getByText('The list')).toBeTruthy();
    });
});
