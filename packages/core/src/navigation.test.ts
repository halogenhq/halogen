import { describe, expect, it } from 'vitest';
import { hasActiveChild, matches, mostUrgentBadge, navigationItems, navigationPlace } from './navigation';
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

    it('keeps a star that ends a path to the segment that it follows', () => {
        expect(matches('/admin/media*', '/admin/media')).toBe(true);
        expect(matches('/admin/media*', '/admin/media/4/edit')).toBe(true);
        expect(matches('/admin/media*', '/admin/media-library')).toBe(false);
        expect(matches('/admin/*', '/admin/media-library')).toBe(true);
    });

    it('leaves the query out unless the pattern has one', () => {
        expect(matches('/admin', '/admin?range=30d#sales')).toBe(true);
        expect(matches('/admin', '/admin/posts?range=30d')).toBe(false);
        expect(matches('/admin/posts?tab=draft', '/admin/posts')).toBe(false);
        expect(matches('/admin/posts?tab=draft', '/admin/posts?tab=draft#top')).toBe(true);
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

describe('mostUrgentBadge', () => {
    it('picks a danger count over a warning, a status over a custom colour, and either over primary and gray', () => {
        const [quiet, gray, teal, success, warning, danger] = (
            [undefined, 'gray', 'custom:teal', 'success', 'warning', 'danger'] as const
        ).map((color, index) => ({ label: String(index), color }));
        expect(mostUrgentBadge([quiet, warning, danger, success])).toBe(danger);
        expect(mostUrgentBadge([success, warning])).toBe(warning);
        expect(mostUrgentBadge([gray, teal])).toBe(teal);
        expect(mostUrgentBadge([teal, success])).toBe(success);
        expect(mostUrgentBadge([quiet, gray])).toBe(quiet);
        expect(mostUrgentBadge([])).toBeUndefined();
    });
});
