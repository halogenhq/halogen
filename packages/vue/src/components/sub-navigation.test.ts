// @vitest-environment jsdom
import type { NavigationBadge, SubNavigationItem, SubNavigationPosition } from '@halogenhq/core';
import { router } from '@inertiajs/vue3';
import { screen } from '@testing-library/vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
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
});
