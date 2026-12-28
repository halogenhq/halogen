// @vitest-environment jsdom
import type { NavigationBadge, SubNavigationItem, SubNavigationPosition } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { cleanup, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { SubNavigation } from '@/components/sub-navigation';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';
import { english } from '@/test/catalog';

const layout = vi.hoisted(() => ({
    position: undefined as SubNavigationPosition | undefined,
    badges: undefined as Record<string, NavigationBadge> | undefined,
}));

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => ({
        url: '/admin/posts/4/tags',
        props: {
            panel: { locale: 'en', catalogUrl: english, subNavigationPosition: layout.position },
            subNavigationBadges: layout.badges,
        },
    }),
}));

function windowWidth(px: number) {
    vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(px);
}

beforeEach(() => {
    vi.spyOn(router, 'visit').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
    layout.position = undefined;
    layout.badges = undefined;
});

const pages: SubNavigationItem[] = [
    { label: 'View', icon: 'eye', url: 'http://localhost/admin/posts/4' },
    { label: 'Comments', icon: 'message-square', url: 'http://localhost/admin/posts/4/comments' },
    { label: 'Tags', icon: 'tags', url: 'http://localhost/admin/posts/4/tags', isActive: true },
];

function renderTags(items: SubNavigationItem[] = pages) {
    return render(
        <SubNavigation items={items}>
            <p>The tags</p>
        </SubNavigation>,
    );
}

const tabNames = (nav: HTMLElement) =>
    within(nav)
        .getAllByRole('tab')
        .map((tab) => tab.textContent);

describe('SubNavigation', () => {
    // Tailwind's `group-data-*/tabs:` variants match any ancestor, so a tab list in the page would take the route tabs'
    // orientation beside its own: a vertical list's bar shrank to a dot, and a horizontal one stacked under a column.
    it.each([
        ['top', 1440, 'vertical'],
        [undefined, 1440, 'horizontal'],
    ] as const)(
        'keeps the page outside the %s tabs, so the tab lists in it keep their own %s orientation',
        (set, width, inner) => {
            layout.position = set;
            windowWidth(width);
            render(
                <SubNavigation items={pages}>
                    <Tabs defaultValue="profile" orientation={inner}>
                        <TabsList variant="line" aria-label="Sections">
                            <TabsTrigger value="profile">Profile</TabsTrigger>
                        </TabsList>
                    </Tabs>
                </SubNavigation>,
            );
            const routes = screen.getByRole('tablist', { name: 'Pages' }).closest('[data-slot="tabs"]')!;
            const sections = screen.getByRole('tablist', { name: 'Sections' });
            expect(routes.contains(sections)).toBe(false);
            expect(sections.parentElement!.parentElement!.closest('[data-slot="tabs"]')).toBeNull();
            expect(screen.queryByRole('tabpanel', { name: 'Tags' })).toBeNull();
            expect(screen.getByRole('tab', { selected: true, name: 'Tags' }).hasAttribute('aria-controls')).toBe(false);
        },
    );

    it.each([
        [undefined, 1440, 'start', 'vertical'],
        ['end', 1440, 'end', 'vertical'],
        ['top', 1440, 'top', 'horizontal'],
        [undefined, 390, 'start', 'horizontal'],
        ['end', 390, 'end', 'horizontal'],
    ] as const)(
        'lays the tabs out at the position %s that the panel sets, in a %i px window',
        (set, width, position, orientation) => {
            layout.position = set;
            windowWidth(width);
            renderTags();
            const list = screen.getByRole('tablist', { name: 'Pages' });
            expect(list.getAttribute('aria-orientation') ?? 'horizontal').toBe(orientation);
            const frame = list.closest<HTMLElement>('[data-halogen-sub-navigation]')!;
            expect(frame.dataset.halogenSubNavigation).toBe(position);
            const nav = screen.getByRole('navigation', { name: 'Pages' });
            expect(nav.className.includes('w-56'), 'a column beside the page').toBe(orientation === 'vertical');
        },
    );

    it('fades the edge of its row where tabs scroll out of view (UX-053)', () => {
        layout.position = 'top';
        vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockReturnValue(504);
        vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(358);
        renderTags();
        const nav = screen.getByRole('navigation', { name: 'Pages' });
        const edges = nav.querySelector<HTMLElement>('[data-scrolled-end]');
        expect(edges?.hasAttribute('data-scrolled-start')).toBe(false);
        expect(edges?.className).toContain('data-[scrolled-end]:after:opacity-100');
    });

    it('keeps the rows of a column at the height of navigation items (UX-055)', () => {
        windowWidth(1440);
        renderTags();
        for (const tab of screen.getAllByRole('tab')) {
            expect(tab.className).toContain('group-data-vertical/tabs:min-h-8');
        }
    });

    it("draws each member's count as plain text once the page loads them", () => {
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
        expect(tabNames(nav)).toEqual(['Settings', 'Redirects']);

        layout.badges = { 'http://localhost/admin/website/redirects': { label: '4', color: 'danger' } };
        rerender(page());
        expect(tabNames(nav)).toEqual(['Settings', 'Redirects4']);
        const count = within(nav).getByText('4');
        expect(count.className).toContain('tabular-nums');
        expect(count.className).toContain('color-danger');
        expect(count.className).not.toMatch(/rounded|bg-/);
    });
});
