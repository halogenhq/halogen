// @vitest-environment jsdom
import type { SubNavigationItem } from '@halogenhq/core';
import { cleanup, render, screen, within } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../../crates/halogen/resources/lang/en.json';
import { SubNavigation } from '@/components/sub-navigation';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: () => ({ url: '/admin/posts/4/tags', props: { panel: { locale: 'en' }, translations } }),
}));

afterEach(cleanup);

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
        const nav = screen.getByRole('navigation', { name: 'Record pages' });
        const links = within(nav).getAllByRole('link');
        expect(links.map((link) => link.textContent)).toEqual(['View', 'Comments', 'Tags']);
        expect(links.map((link) => link.getAttribute('href'))).toEqual(pages.map((page) => page.url));
        expect(within(nav).getByRole('link', { current: 'page' }).textContent).toBe('Tags');
        expect(screen.getByText('The tags')).toBeTruthy();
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
