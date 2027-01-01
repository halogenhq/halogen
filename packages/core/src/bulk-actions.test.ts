import { describe, expect, it } from 'vitest';
import { bulkActionUrl, bulkSelection, isInSelection } from './bulk-actions';
import type { Action, TableQuery } from './contract.gen';

const publish: Action = { name: 'publish selected', label: 'Publish', requiresConfirmation: false };
const query: TableQuery = {
    search: 'rust',
    searchColumns: { email: 'example.com' },
    sort: [{ name: 'title', descending: true }],
    group: null,
    page: 2,
    cursor: null,
    perPage: 10,
    filters: { status: ['draft', 'ready'] },
    tab: 'mine',
};
const some = { keys: new Set(['1', '3']), page: 'some', allMatching: false, except: [] } as const;
const all = { keys: new Set(['1', '3']), page: 'some', allMatching: true, except: ['2'] } as const;

describe('bulk actions', () => {
    it("run under the list's query only with every matching record selected, whose page and order don't matter", () => {
        const url = '/admin/posts/bulk-actions/publish%20selected';
        expect(bulkActionUrl('/admin/posts', publish, query, false)).toBe(url);
        const every = new URL(bulkActionUrl('/admin/posts', publish, query, true), 'http://localhost');
        expect(every.pathname).toBe(url);
        expect([...every.searchParams]).toEqual([
            ['search', 'rust'],
            ['tab', 'mine'],
            ['search_columns[email]', 'example.com'],
            ['filter[status][]', 'draft'],
            ['filter[status][]', 'ready'],
        ]);
        const bare = { ...query, search: null, searchColumns: {}, filters: {}, tab: null };
        const cleared = new URL(bulkActionUrl('/admin/posts', publish, bare, true), 'http://localhost');
        expect([...cleared.searchParams]).toEqual([['filter[]', '']]);
    });

    it('run on the records of the layout that the list shows', () => {
        const calendar: TableQuery = {
            ...query,
            filters: {},
            layout: 'calendar',
            calendar: 'week',
            date: '2026-12-24',
        };
        const every = new URL(bulkActionUrl('/admin/meetups', publish, calendar, true), 'http://localhost');
        expect(Object.fromEntries(every.searchParams)).toMatchObject({
            layout: 'calendar',
            calendar: 'week',
            date: '2026-12-24',
        });
        const planner: TableQuery = { ...calendar, layout: 'planner', calendar: undefined, planner: 'month' };
        const planned = new URL(bulkActionUrl('/admin/meetups', publish, planner, true), 'http://localhost');
        expect(Object.fromEntries(planned.searchParams)).toMatchObject({
            layout: 'planner',
            planner: 'month',
            date: '2026-12-24',
        });
    });

    it('post the selected keys with the versions that an action requires, or every match but those left out', () => {
        expect(bulkSelection({ ...some, except: [] })).toEqual({ keys: ['1', '3'] });
        expect(bulkSelection({ ...some, except: [] }, { '1': '"v4"' })).toEqual({
            keys: ['1', '3'],
            versions: { '1': '"v4"' },
        });
        expect(bulkSelection({ ...all, except: ['2'] }, { '1': '"v4"' })).toEqual({ all: true, except: ['2'] });
    });

    it('take the selected rows, or each row but those left out', () => {
        expect(['1', '2', '4'].map((key) => isInSelection({ ...some, except: [] }, key))).toEqual([true, false, false]);
        expect(['1', '2', '4'].map((key) => isInSelection({ ...all, except: ['2'] }, key))).toEqual([
            true,
            false,
            true,
        ]);
    });
});
