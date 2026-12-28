// @vitest-environment jsdom
import type { NavigationBadge, SubNavigationItem, SubNavigationPosition } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { screen, within } from '@testing-library/vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h, nextTick } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import SubNavigation from '@/components/sub-navigation.vue';
import { Tabs, TabsList, TabsTrigger } from '@/components/ui/tabs';

// The page's part of the layout.
const show = (position?: SubNavigationPosition, badges?: Record<string, NavigationBadge>) =>
    showPage('/admin/posts/4/tags', {
        panel: { subNavigationPosition: position },
        subNavigationBadges: badges,
    });

function windowWidth(px: number) {
    vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(px);
}

beforeEach(() => {
    show();
    vi.spyOn(router, 'visit').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const pages: SubNavigationItem[] = [
    { label: 'View', icon: 'eye', url: 'http://localhost/admin/posts/4' },
    { label: 'Comments', icon: 'message-square', url: 'http://localhost/admin/posts/4/comments' },
    { label: 'Tags', icon: 'tags', url: 'http://localhost/admin/posts/4/tags', isActive: true },
];

async function renderTags(items: SubNavigationItem[] = pages) {
    return await render(() => h(SubNavigation, { items }, () => h('p', null, 'The tags')));
}

const tabNames = (nav: HTMLElement) =>
    within(nav)
        .getAllByRole('tab')
        .map((tab) => tab.textContent?.trim());

describe('SubNavigation', () => {
    // Tailwind's `group-data-*/tabs:` variants match any ancestor, so a tab list in the page would take the route tabs'
    // orientation beside its own: a vertical list's bar shrank to a dot, and a horizontal one stacked under a column.
    it.each([
        ['top', 1440, 'vertical'],
        [undefined, 1440, 'horizontal'],
    ] as const)(
        'keeps the page outside the %s tabs, so the tab lists in it keep their own %s orientation',
        async (set, width, inner) => {
            show(set);
            windowWidth(width);
            await render(() =>
                h(SubNavigation, { items: pages }, () =>
                    h(Tabs, { defaultValue: 'profile', orientation: inner }, () =>
                        h(TabsList, { variant: 'line', 'aria-label': 'Sections' }, () =>
                            h(TabsTrigger, { value: 'profile' }, () => 'Profile'),
                        ),
                    ),
                ),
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
        async (set, width, position, orientation) => {
            show(set);
            windowWidth(width);
            await renderTags();
            const list = screen.getByRole('tablist', { name: 'Pages' });
            expect(list.getAttribute('aria-orientation') ?? 'horizontal').toBe(orientation);
            const frame = list.closest<HTMLElement>('[data-halogen-sub-navigation]')!;
            expect(frame.dataset.halogenSubNavigation).toBe(position);
            const nav = screen.getByRole('navigation', { name: 'Pages' });
            expect(nav.className.includes('w-56'), 'a column beside the page').toBe(orientation === 'vertical');
        },
    );

    it('fades the edge of its row where tabs scroll out of view (UX-053)', async () => {
        show('top');
        vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockReturnValue(504);
        vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(358);
        await renderTags();
        const nav = screen.getByRole('navigation', { name: 'Pages' });
        const edges = nav.querySelector<HTMLElement>('[data-scrolled-end]');
        expect(edges?.hasAttribute('data-scrolled-start')).toBe(false);
        expect(edges?.className).toContain('data-[scrolled-end]:after:opacity-100');
    });

    it('keeps the rows of a column at the height of navigation items (UX-055)', async () => {
        windowWidth(1440);
        await renderTags();
        for (const tab of screen.getAllByRole('tab')) {
            expect(tab.className).toContain('group-data-vertical/tabs:min-h-8');
        }
    });

    it("draws each member's count as plain text once the page loads them", async () => {
        const members: SubNavigationItem[] = [
            { label: 'Settings', icon: 'settings', url: 'http://localhost/admin/website/settings', isActive: true },
            { label: 'Redirects', icon: 'route', url: 'http://localhost/admin/website/redirects' },
        ];
        const page = () => h(SubNavigation, { items: members }, () => h('p', null, 'The settings'));
        await render(page);
        const nav = screen.getByRole('navigation', { name: 'Pages' });
        expect(tabNames(nav)).toEqual(['Settings', 'Redirects']);

        show(undefined, { 'http://localhost/admin/website/redirects': { label: '4', color: 'danger' } });
        await nextTick();
        expect(tabNames(nav)).toEqual(['Settings', 'Redirects 4']);
        const count = within(nav).getByText('4');
        expect(count.className).toContain('tabular-nums');
        expect(count.className).toContain('color-danger');
        expect(count.className).not.toMatch(/rounded|bg-/);
    });
});
