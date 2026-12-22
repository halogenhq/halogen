import { describe, expect, it } from 'vitest';
import {
    activeView,
    opensDefaultView,
    sameViewQuery,
    savedViewsUrl,
    shownView,
    viewGroups,
    viewQuery,
    viewUrl,
} from './saved-views';
import { defaultLayout, withVisibility } from './table-layout';
import type { SavedView } from './contract.gen';

const view = (id: string, query: string, isOwn = true): SavedView => ({
    id,
    name: id,
    state: { query, layout: null },
    shared: !isOwn,
    isDefault: false,
    isOwn,
});

describe('saved views', () => {
    it('address the views of a list and the list with a view', () => {
        expect(savedViewsUrl('/admin/posts')).toBe('/admin/posts/saved-views');
        expect(savedViewsUrl('/admin/posts', '01J0')).toBe('/admin/posts/saved-views/01J0');
        expect(viewUrl('/admin/posts', 'tab=spam')).toBe('/admin/posts?tab=spam');
        expect(viewUrl('/admin/posts', '')).toBe('/admin/posts');
    });

    it("keep a list's query without its page", () => {
        expect(viewQuery('/admin/posts?sort=-title&page=3&filter[stage][0]=draft#top')).toBe(
            'sort=-title&filter%5Bstage%5D%5B%5D=draft',
        );
        expect(viewQuery('cursor=abc')).toBe('');
        expect(viewQuery('/admin/posts')).toBe('');
    });

    it('tell queries alike whatever the order of their parameters', () => {
        expect(sameViewQuery('tab=spam&group=', '/admin/comments?group=&tab=spam&page=2')).toBe(true);
        expect(sameViewQuery('filter%5Bstage%5D%5B%5D=draft', 'filter[stage][0]=draft')).toBe(true);
        expect(sameViewQuery('tab=spam', 'tab=spam&group=')).toBe(false);
        expect(sameViewQuery('', '/admin/comments')).toBe(true);
    });

    it("find the view that the list shows, the user's own before a shared one", () => {
        const views = [view('mine', 'tab=spam'), view('theirs', 'tab=spam', false), view('other', 'tab=approved')];
        expect(activeView(views, '/admin/comments?tab=spam')?.id).toBe('mine');
        expect(activeView(views, '/admin/comments?tab=pending')).toBeUndefined();
        expect(viewGroups(views)).toEqual({ mine: [views[0], views[2]], shared: [views[1]] });
    });

    it('say which one the list is in, and whether the user changed the list since', () => {
        const columns = [{ name: 'body' }];
        const layout = defaultLayout([]);
        const hidden = withVisibility(layout, 'body', false);
        const laidOut = { ...view('laid out', 'tab=spam'), state: { query: 'tab=spam', layout: hidden } };
        const views = [laidOut, view('sorted', 'sort=-id')];
        const shown = (url: string, chosen?: string, shows = layout) => {
            const found = shownView(views, { url, layout: shows, columns }, chosen);
            return found && [found.view.id, found.isEdited];
        };
        expect(shown('?tab=spam', undefined, hidden)).toEqual(['laid out', false]);
        expect(shown('?tab=spam')).toEqual(['laid out', true]);
        expect(shown('?sort=id', 'sorted')).toEqual(['sorted', true]);
        expect(shown('?sort=id')).toBeUndefined();
        // Clearing the list leaves the view.
        expect(shown('/admin/comments', 'sorted')).toBeUndefined();
    });

    it('open the bare list with a default of the user alone, which holds a query', () => {
        const byDefault = (saved: SavedView): SavedView => ({ ...saved, isDefault: true });
        expect(opensDefaultView([view('other', ''), byDefault(view('mine', 'tab=spam'))])).toBe(true);
        expect(opensDefaultView([view('mine', 'tab=spam')])).toBe(false);
        expect(opensDefaultView([byDefault(view('mine', ''))])).toBe(false);
        expect(opensDefaultView([byDefault(view('theirs', 'tab=spam', false))])).toBe(false);
    });
});
