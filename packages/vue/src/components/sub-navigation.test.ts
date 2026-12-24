// @vitest-environment jsdom
import type { NavigationBadge, SubNavigationItem, SubNavigationPosition } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { fireEvent, screen, within } from '@testing-library/vue';
import userEvent from '@testing-library/user-event';
import axe from 'axe-core';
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

let visit: ReturnType<typeof vi.spyOn>;

beforeEach(() => {
    show();
    visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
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
    it("links the record's pages as tabs in its landmark, the open one selected and current", async () => {
        await renderTags();
        const nav = screen.getByRole('navigation', { name: 'Pages' });
        const list = within(nav).getByRole('tablist', { name: 'Pages' });
        const tabs = within(list).getAllByRole('tab');
        expect(tabs.map((tab) => tab.textContent?.trim())).toEqual(['View', 'Comments', 'Tags']);
        expect(tabs.map((tab) => tab.getAttribute('href'))).toEqual(pages.map((page) => page.url));
        const selected = within(list).getByRole('tab', { selected: true });
        expect(selected.textContent?.trim()).toBe('Tags');
        expect(selected.getAttribute('aria-current')).toBe('page');
        const { violations } = await axe.run(document.body, {
            runOnly: { type: 'tag', values: ['wcag2a', 'wcag2aa', 'wcag21a', 'wcag21aa', 'wcag22a', 'wcag22aa'] },
            rules: { 'color-contrast': { enabled: false } },
        });
        expect(violations.map(({ id, nodes }) => `${id}: ${nodes.map((node) => node.html).join(', ')}`)).toEqual([]);
    });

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

    it('visits the page of a tab that is clicked', async () => {
        await renderTags();
        await fireEvent.click(screen.getByRole('tab', { name: 'Comments' }));
        expect(visit).toHaveBeenCalledWith('http://localhost/admin/posts/4/comments', expect.anything());
    });

    it('moves the focus with the arrow keys without a visit, and visits the focused tab on Enter', async () => {
        show('top');
        const user = userEvent.setup();
        await renderTags();
        await user.tab();
        expect(document.activeElement).toBe(screen.getByRole('tab', { name: 'Tags' }));
        await user.keyboard('{Home}');
        expect(document.activeElement).toBe(screen.getByRole('tab', { name: 'View' }));
        await user.keyboard('{ArrowRight}');
        expect(document.activeElement).toBe(screen.getByRole('tab', { name: 'Comments' }));
        expect(visit).not.toHaveBeenCalled();
        expect(screen.getByRole('tab', { selected: true }).textContent?.trim()).toBe('Tags');
        await user.keyboard('{Enter}');
        expect(visit).toHaveBeenCalledWith('http://localhost/admin/posts/4/comments', expect.anything());
    });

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

    it('redraws the counts that a write reloads, and drops one whose count is gone', async () => {
        const records: SubNavigationItem[] = [
            { label: 'View', icon: 'eye', url: 'http://localhost/admin/posts/4', isActive: true },
            { label: 'Comments', icon: 'message-square', url: 'http://localhost/admin/posts/4/comments' },
        ];
        const page = () => h(SubNavigation, { items: records }, () => h('p', null, 'The post'));
        show(undefined, { 'http://localhost/admin/posts/4/comments': { label: '2', color: 'warning' } });
        await render(page);
        const nav = screen.getByRole('navigation', { name: 'Pages' });
        expect(tabNames(nav)).toEqual(['View', 'Comments 2']);

        show(undefined, { 'http://localhost/admin/posts/4/comments': { label: '3', color: 'warning' } });
        await nextTick();
        expect(tabNames(nav)).toEqual(['View', 'Comments 3']);

        show(undefined, {});
        await nextTick();
        expect(tabNames(nav)).toEqual(['View', 'Comments']);
    });

    it('shows the content alone on a page outside a record', async () => {
        await render(() => h(SubNavigation, { items: undefined }, () => h('p', null, 'The list')));
        expect(screen.queryByRole('navigation')).toBeNull();
        expect(screen.queryByRole('tabpanel')).toBeNull();
        expect(screen.getByText('The list')).toBeTruthy();
    });
});
