// @vitest-environment jsdom
import type { NavigationBadge, SubNavigationItem, SubNavigationPosition } from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { cleanup, render, screen } from '@testing-library/react';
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
});
