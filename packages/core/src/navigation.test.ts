import { describe, expect, it } from 'vitest';
import { hasActiveChild, matches, navigationItems, navigationPlace } from './navigation';
import type { NavigationItem } from './contract.gen';

const item = (label: string, url: string, children?: NavigationItem[]): NavigationItem => ({
    label,
    url,
    activePattern: `${url}*`,
    children,
});

describe('navigationPlace', () => {
    it('keeps the navigation in the sidebar unless the panel moves it to the topbar or leaves it out', () => {
        expect(navigationPlace({})).toBe('sidebar');
        expect(navigationPlace({ topNavigation: true })).toBe('topbar');
        expect(navigationPlace({ withoutNavigation: true })).toBe('none');
    });
});

describe('matches', () => {
    it('matches any run of characters at a star and the rest literally', () => {
        expect(matches('/admin/posts*', '/admin/posts/1/edit')).toBe(true);
        expect(matches('/admin/posts*', '/admin/post')).toBe(false);
        expect(matches('/admin/posts?tab=draft', '/admin/posts?tab=draft')).toBe(true);
        expect(matches('/admin/posts?tab=draft', '/admin/postsXtab=draft')).toBe(false);
    });
});

describe('the children of an item', () => {
    const categories = item('Categories', '/admin/categories');
    const posts = item('Posts', '/admin/posts', [categories]);

    it('follow their parent among the navigation items', () => {
        const groups = [{ label: 'Newsroom', items: [posts, item('Comments', '/admin/comments')] }];
        expect(navigationItems(groups).map((each) => each.label)).toEqual(['Posts', 'Categories', 'Comments']);
    });

    it('make their parent active while one of them is', () => {
        expect(hasActiveChild(posts, '/admin/categories/3/edit')).toBe(true);
        expect(hasActiveChild(posts, '/admin/posts')).toBe(false);
        expect(hasActiveChild(categories, '/admin/categories')).toBe(false);
    });
});
