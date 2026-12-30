import { describe, expect, it } from 'vitest';
import {
    activeItem,
    backCrumb,
    matches,
    mostUrgentBadge,
    navigationItems,
    navigationPlace,
    recordCrumb,
} from './navigation';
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

    it("takes a page's path with a slash at its end", () => {
        expect(matches('/admin', '/admin/')).toBe(true);
        expect(matches('/admin', '/admin/?from=/posts/')).toBe(true);
        expect(matches('/admin/posts?tab=draft', '/admin/posts/?tab=draft')).toBe(true);
        expect(matches('/', '/')).toBe(true);
        expect(matches('/admin', '/')).toBe(false);
    });
});

describe('the children of an item', () => {
    const categories = item('Categories', '/admin/categories');
    const posts = item('Posts', '/admin/posts', [categories]);

    it('follow their parent among the navigation items', () => {
        const groups = [{ label: 'Newsroom', items: [posts, item('Comments', '/admin/comments')] }];
        expect(navigationItems(groups).map((each) => each.label)).toEqual(['Posts', 'Categories', 'Comments']);
    });

    it('are current themselves, one item at a time', () => {
        const create = { label: 'New post', url: '/admin/posts/create', activePattern: '/admin/posts/create' };
        const groups = [{ label: 'Newsroom', items: [posts, create] }];
        const at = (url: string) => activeItem(groups, url)?.label;
        expect(at('/admin/categories/3/edit')).toBe('Categories');
        expect(at('/admin/posts/4?tab=draft')).toBe('Posts');
        expect(at('/admin/posts/create')).toBe('New post');
        expect(at('/admin/comments')).toBeUndefined();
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

describe('backCrumb', () => {
    const website = { title: 'Website', href: '/admin/website' };
    const redirects = { title: 'Redirects', href: '/admin/website/redirects' };
    const cluster = ['/admin/website/settings', '/admin/website/redirects', '/admin/website/check-link'].map((url) => ({
        url,
    }));
    const meetups = { title: 'Meetups', href: '/admin/meetups' };
    const meetup = { title: 'Talk', href: '/admin/meetups/6' };
    const record = ['/admin/meetups/6', '/admin/meetups/6/edit', '/admin/meetups/6/agenda-items'].map((url) => ({
        url,
    }));

    it('leaves a cluster out from its members, since it opens the first of them', () => {
        expect(backCrumb([website, { title: 'Settings' }], cluster)).toBeUndefined();
        expect(backCrumb([website, { title: 'Redirects' }], cluster)).toBeUndefined();
    });

    it('leads from a record of a cluster to the record, and from the record or a new one to its list', () => {
        const title = { title: '/posts/old', href: '/admin/website/redirects/1' };
        expect(backCrumb([website, redirects, title, { title: 'Edit' }], cluster)).toBe(title);
        expect(backCrumb([website, redirects, { title: '/posts/old' }, { title: 'View' }], cluster)).toBe(redirects);
        expect(backCrumb([website, redirects, { title: 'Create' }], cluster)).toBe(redirects);
    });

    it("leads from a record's own pages to the record, and from the record to its list, whatever its tabs", () => {
        expect(backCrumb([meetups, meetup, { title: 'Agenda' }], record)).toBe(meetup);
        expect(backCrumb([meetups, meetup, { title: 'Edit' }])).toBe(meetup);
        expect(backCrumb([meetups, { title: 'Talk' }, { title: 'View' }], record)).toBe(meetups);
        expect(backCrumb([meetups, { title: 'Talk' }, { title: 'View' }], record.slice(0, 1))).toBe(meetups);
    });

    it('names the record that a page of its own sits under, and neither a list nor a cluster', () => {
        expect(recordCrumb([meetups, meetup, { title: 'Agenda' }], record)).toBe(meetup);
        const unviewed = { title: 'Talk' };
        expect(recordCrumb([meetups, unviewed, { title: 'Agenda' }], record.slice(1))).toBe(unviewed);
        expect(recordCrumb([meetups, { title: 'Create' }])).toBeUndefined();
        expect(recordCrumb([website, redirects, { title: 'Create' }], cluster)).toBeUndefined();
        expect(recordCrumb([website, { title: 'Settings' }], cluster)).toBeUndefined();
    });

    it('needs a crumb above the page that links somewhere', () => {
        expect(backCrumb([{ title: 'Posts' }])).toBeUndefined();
        expect(backCrumb([{ title: 'Staff' }, { title: 'Top writers' }])).toBeUndefined();
    });
});
