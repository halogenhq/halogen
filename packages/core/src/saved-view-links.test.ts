// @vitest-environment jsdom
import { router } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { SavedViewLink, TableLayout } from './contract.gen';
import { openSavedView } from './saved-view-links';

const owner = { auth: { user: { id: 7 } }, panel: { tenant: { url: '/admin/forge' } } };
const layout: TableLayout = {
    columnOrder: ['title'],
    pinned: [],
    columnSizing: {},
    columnVisibility: {},
    density: 'compact',
};
const link = (query: string, kept: TableLayout | null): SavedViewLink => ({
    id: '1',
    name: 'Spam',
    listLabel: 'Comments',
    listUrl: '/admin/forge/comments',
    isOwn: true,
    state: { query, layout: kept },
});

describe('openSavedView', () => {
    const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
    afterEach(() => {
        localStorage.clear();
        visit.mockClear();
    });

    it("visits the list with the view's query, and lays it out as the view does", () => {
        openSavedView(owner, link('tab=spam', layout));
        expect(visit).toHaveBeenCalledWith('/admin/forge/comments?tab=spam');
        expect(JSON.parse(localStorage.getItem('halogen:layout:7@/admin/forge:/admin/forge/comments')!)).toEqual(
            layout,
        );
    });

    it("leaves the user's layout and their default view out of a view without either", () => {
        openSavedView(owner, link('', null));
        expect(visit).toHaveBeenCalledWith('/admin/forge/comments?page=1');
        expect(localStorage).toHaveLength(0);
    });
});
