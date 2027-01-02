// @vitest-environment jsdom
import { router, type VisitOptions } from '@inertiajs/core';
import { announce } from '@ui-sdk/core';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Records, Resource, Table, TableQuery, TableWidgetData } from './contract.gen';
import type { Translator } from './i18n';
import {
    ANNOUNCE_DELAY,
    carriedList,
    createListSession,
    shownTab,
    widgetListUrl,
    type ListSessionOptions,
} from './list-session';
import { rememberedQuery, rememberQuery } from './remembered-query';

vi.mock('@ui-sdk/core', () => ({ announce: vi.fn() }));

const query: TableQuery = {
    search: null,
    searchColumns: {},
    sort: [],
    group: null,
    page: 1,
    cursor: null,
    perPage: 10,
    filters: {},
    tab: null,
};
const owner = { auth: { user: { id: 7 } }, panel: {} };
const records = (total: number) =>
    ({
        data: [{ id: 1 }],
        total,
        from: 1,
        to: 1,
        current_page: 1,
        last_page: total,
        per_page: 10,
    }) as unknown as Records;
const tableOf = (table: object) =>
    ({ slug: 'posts', table: { columns: [], filters: [], ...table } }) as unknown as Resource;

const get = vi.spyOn(router, 'get');
const visit = vi.spyOn(router, 'visit');
const replace = vi.spyOn(router, 'replace');
let stop = () => {};

function list(options: Partial<ListSessionOptions> = {}) {
    let all: ListSessionOptions = {
        resource: tableOf({}),
        base: '/admin/posts',
        query,
        records: records(3),
        searchCapped: false,
        hasDefaultView: false,
        queryProps: [],
        owner,
        t: ((key: string, params?: object) => `${key} ${JSON.stringify(params ?? {})}`) as unknown as Translator,
        ...options,
    };
    const session = createListSession(all);
    return {
        session,
        // As the page's next props do.
        show: (next: Partial<ListSessionOptions>) => {
            all = { ...all, ...next };
            session.setOptions(all);
        },
    };
}

const asked = () => get.mock.lastCall as unknown as [string, Record<string, unknown>, VisitOptions];
const remembered = () => rememberedQuery('list', owner, '/admin/posts');

beforeEach(() => {
    for (const method of [get, visit, replace]) method.mockImplementation(() => {});
    window.history.replaceState(null, '', '/admin/posts');
    localStorage.clear();
});

afterEach(() => {
    stop();
    stop = () => {};
    if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
    vi.clearAllMocks();
    vi.useRealTimers();
});

describe('createListSession', () => {
    it('visits the list with its query and each change, for the props that follow it', () => {
        const { session } = list({
            query: { ...query, search: 'rust', filters: { status: 'draft' }, page: 3 },
            queryProps: ['headerWidgets'],
        });
        session.sort('-title');
        const [url, data, options] = asked();
        expect(url).toBe('/admin/posts');
        expect(data).toEqual({ search: 'rust', sort: '-title', per_page: 10, 'filter[status]': 'draft' });
        expect(options.only).toEqual(expect.arrayContaining(['records', 'query', 'headerWidgets']));

        session.visit({ page: 4 });
        expect(asked()[1]).toMatchObject({ search: 'rust', page: 4 });
        session.changeFilter('author', '2');
        expect(asked()[1]).toMatchObject({ 'filter[status]': 'draft', 'filter[author]': '2' });
        session.changeFilter('status', undefined);
        expect(asked()[1]).not.toHaveProperty('filter[status]');
        session.reset();
        expect(asked()[1]).toEqual({ per_page: 10 });
        session.open('/admin/posts?tab=drafts');
        expect(visit).toHaveBeenCalledWith('/admin/posts?tab=drafts', expect.objectContaining({ replace: true }));
    });

    it("asks for the board's columns only on its way to the board", () => {
        const { session, show } = list();
        session.visit({ search: 'rust' });
        expect(asked()[2].only).not.toContain('boardColumns');
        session.showLayout('board');
        expect(asked()[2].only).toContain('boardColumns');

        show({ query: { ...query, layout: 'board' } });
        session.visit({ search: 'rust' });
        expect(asked()[2].only).toContain('boardColumns');
        session.showLayout(undefined);
        expect(asked()[2].only).not.toContain('boardColumns');

        session.open('/admin/posts?layout=board&tab=spam');
        expect(visit.mock.lastCall?.[1]?.only).toContain('boardColumns');
        session.open('/admin/posts?tab=spam');
        expect(visit.mock.lastCall?.[1]?.only).not.toContain('boardColumns');

        session.showLayout('planner');
        expect(asked()[2].only).toContain('plannerRows');
        expect(asked()[2].only).not.toContain('boardColumns');
    });

    it('tells while a visit loads', () => {
        const { session } = list();
        const listener = vi.fn();
        session.subscribe(listener);
        session.showTab('drafts');
        asked()[2].onStart?.({} as never);
        expect(session.getSnapshot().loading).toBe(true);
        asked()[2].onFinish?.({} as never);
        expect(session.getSnapshot().loading).toBe(false);
        expect(listener).toHaveBeenCalledTimes(2);
    });

    it('searches once for what the inputs hold, which start again only as something else moves the searches', () => {
        const { session, show } = list();
        const { searched } = session.getSnapshot();
        session.search({ '': 'rust' });
        session.search({ '': 'rust' });
        expect(get).toHaveBeenCalledOnce();
        expect(asked()[1]).toMatchObject({ search: 'rust' });

        // The list renders again before the search's page comes, and then with it.
        show({});
        show({ query: { ...query, search: 'rust' } });
        expect(session.getSnapshot().searched, 'the inputs keep what the user types').toBe(searched);
        show({ query: { ...query, search: 'go' } });
        expect(session.getSnapshot().searched, "the browser's history went back").toEqual({ '': 'go' });
        session.reset();
        expect(session.getSnapshot().searched).toEqual({ '': '' });
    });

    it('shows the query of a table that sorts and searches in the browser in the address alone', () => {
        const { session } = list({ resource: tableOf({ clientSide: true }) });
        session.sort('-title');
        const shown = replace.mock.lastCall![0] as { url: string; props: (current: object) => object };
        expect(shown.url).toBe('/admin/posts?sort=-title&page=1&per_page=10');
        expect(shown.props({ records: 1, query })).toEqual({
            records: 1,
            query: { ...query, sort: [{ name: 'title', descending: true }] },
        });
        session.search({ '': 'rust', email: '' });
        expect((replace.mock.lastCall![0] as typeof shown).props({ query })).toEqual({
            query: { ...query, search: 'rust', searchColumns: {} },
        });
        expect(get).not.toHaveBeenCalled();
    });

    it("keeps an embedded table's query in its namespace of the page's address", () => {
        window.history.replaceState(null, '', '/admin/posts/7/edit?tab=seo&comments[page]=2');
        const { session } = list({ embedded: { namespace: 'comments', prop: 'relationManager:comments' } });
        stop = session.start();
        session.sort('title');
        const [url, data, options] = asked();
        expect(url).toBe('/admin/posts/7/edit?tab=seo');
        expect(data).toEqual({ 'comments[sort]': 'title', 'comments[per_page]': 10 });
        expect(options.only).toEqual(['relationManager:comments']);
        expect(remembered(), "its page's address holds it").toBe('');
    });

    it("shows a list's records in another content locale, and an embedded table's in its page's", () => {
        const locales = {
            active: 'en',
            available: [
                { code: 'en', label: 'English' },
                { code: 'vi', label: 'Vietnamese' },
            ],
        };
        const { session } = list({ resource: tableOf({ locales }), query: { ...query, locale: 'en' } });
        session.showLocale('vi');
        expect(asked()[1]).toEqual({ locale: 'vi', per_page: 10 });

        window.history.replaceState(null, '', '/admin/posts/7/edit?locale=vi');
        const embedded = list({
            resource: tableOf({ locales }),
            query: { ...query, locale: 'vi' },
            embedded: { namespace: 'comments', prop: 'relationManager:comments' },
        });
        embedded.session.sort('title');
        expect(asked()[0]).toBe('/admin/posts/7/edit?locale=vi');
        expect(asked()[1]).toEqual({ 'comments[sort]': 'title', 'comments[per_page]': 10 });
    });

    it('hands each change to what opened the table, when that loads it', () => {
        const load = vi.fn();
        const { session } = list({ embedded: { namespace: 'select', prop: '' }, load });
        session.visit({ page: 2 });
        expect(load).toHaveBeenCalledExactlyOnceWith({ page: 2, per_page: 10 });
        expect(get).not.toHaveBeenCalled();
    });

    it('tells the tab and the sort that a visit asks for until it lands', () => {
        const { session } = list();
        const run = () => get.mock.lastCall![2] as { onStart: () => void; onFinish: () => void };
        const pending = () => session.getSnapshot().pending;
        session.showTab('spam');
        run().onStart();
        expect(pending()).toEqual({ tab: 'spam' });
        run().onFinish();
        expect(pending()).toEqual({});
        session.sort('-title');
        run().onStart();
        expect(pending()).toEqual({ sort: [{ name: 'title', descending: true }] });
        run().onFinish();
        session.visit({ page: 2 });
        run().onStart();
        expect(session.getSnapshot()).toMatchObject({ loading: true, pending: {} });
        run().onFinish();
    });

    describe('builds a change on the one that is still on its way', () => {
        const start = () => asked()[2].onStart?.({} as never);
        const finish = (options: VisitOptions) => options.onFinish?.({} as never);

        it('of any kind, and starts again from the first page', () => {
            const { session } = list({ query: { ...query, filters: { status: 'draft' }, page: 3 } });
            session.changeFilter('author', '2');
            start();
            const first = asked()[2];
            session.search({ '': 'rust' });
            // The router ends the visit that this one replaces, then starts it.
            finish(first);
            start();
            expect(asked()[1]).toEqual({
                'filter[author]': '2',
                'filter[status]': 'draft',
                search: 'rust',
                per_page: 10,
            });
            session.sort('-title');
            expect(asked()[1]).toEqual({
                'filter[author]': '2',
                'filter[status]': 'draft',
                search: 'rust',
                sort: '-title',
                per_page: 10,
            });
        });

        it('and keeps the marks of both', () => {
            const { session } = list();
            session.showTab('drafts');
            start();
            session.changeFilter('author', '2');
            start();
            expect(session.getSnapshot().pending).toEqual({ tab: 'drafts', filters: { author: '2' } });
        });

        it("with the filters' defaults after a reset", () => {
            const filters = [{ component: 'SelectFilter', name: 'status', default: 'open' }, { name: 'author' }];
            const { session } = list({ resource: tableOf({ filters }), query: { ...query, filters: { author: '2' } } });
            session.reset();
            start();
            expect(asked()[1]).toEqual({ per_page: 10 });
            session.sort('title');
            start();
            expect(asked()[1]).toEqual({ sort: 'title', per_page: 10 });
            session.changeFilter('author', '3');
            expect(asked()[1]).toEqual({
                'filter[status]': 'open',
                'filter[author]': '3',
                sort: 'title',
                per_page: 10,
            });
        });

        it('and on what the list shows once that visit ended', () => {
            const { session, show } = list();
            session.changeFilter('author', '2');
            start();
            finish(asked()[2]);
            session.sort('title');
            expect(asked()[1], 'a visit that failed').toEqual({ sort: 'title', per_page: 10 });
            start();
            show({ query: { ...query, sort: [{ name: 'title', descending: false }] } });
            finish(asked()[2]);
            session.sort(undefined);
            expect(asked()[1]).toEqual({ per_page: 10 });
        });

        it('in a table that something else loads, until its answer comes or fails to', () => {
            const load = vi.fn();
            const { session, show } = list({ embedded: { namespace: 'select', prop: '' }, load, loading: false });
            const loads = (loading: boolean) => show({ loading });
            session.changeFilter('author', '2');
            expect(session.getSnapshot().pending, 'before it loads').toEqual({});
            loads(true);
            expect(session.getSnapshot().pending).toEqual({ filters: { author: '2' } });
            session.sort('title');
            expect(session.getSnapshot().pending).toHaveProperty('sort');
            expect(load).toHaveBeenLastCalledWith({ 'filter[author]': '2', sort: 'title', per_page: 10 });
            loads(false);
            expect(session.getSnapshot().pending, 'it failed').toEqual({});
            session.search({ '': 'rust' });
            expect(load).toHaveBeenLastCalledWith({ search: 'rust', per_page: 10 });
            loads(true);
            show({ query: { ...query }, loading: false });
            session.visit({ page: 2 });
            expect(load).toHaveBeenLastCalledWith({ page: 2, per_page: 10 });
        });

        it('in a table that sorts in the browser, which asks the server for both', () => {
            const { session } = list({ resource: tableOf({ clientSide: true }) });
            session.changeFilter('author', '2');
            start();
            session.sort('title');
            expect(replace).not.toHaveBeenCalled();
            expect(asked()[1]).toEqual({ 'filter[author]': '2', sort: 'title', per_page: 10 });
        });
    });

    it("announces the summary of the last of its visits' records, and of no other's", () => {
        vi.useFakeTimers();
        const { session, show } = list();
        stop = session.start();
        show({ records: records(4) });
        vi.advanceTimersByTime(ANNOUNCE_DELAY);
        expect(announce, 'a poll').not.toHaveBeenCalled();

        session.visit({ page: 2 });
        show({ records: records(5) });
        vi.advanceTimersByTime(ANNOUNCE_DELAY - 1);
        session.visit({ page: 3 });
        show({ records: records(6) });
        vi.advanceTimersByTime(ANNOUNCE_DELAY - 1);
        expect(announce).not.toHaveBeenCalled();
        vi.advanceTimersByTime(1);
        expect(announce).toHaveBeenCalledExactlyOnceWith(expect.stringContaining('6'));

        session.visit({ page: 4 });
        show({ records: records(7) });
        stop();
        vi.advanceTimersByTime(ANNOUNCE_DELAY);
        expect(announce, 'the user left the list').toHaveBeenCalledOnce();
    });

    it('remembers the query that the list shows, and brings it back once after a redirect to the bare list', () => {
        window.history.replaceState(null, '', '/admin/posts?search=rust');
        const first = list({ query: { ...query, search: 'rust' } });
        stop = first.session.start();
        expect(remembered()).toBe('search=rust');
        stop();

        window.history.replaceState(null, '', '/admin/posts');
        const { session, show } = list();
        stop = session.start();
        expect(visit).toHaveBeenCalledExactlyOnceWith('/admin/posts?search=rust', expect.anything());
        show({ query: { ...query } });
        expect(remembered(), 'the user cleared it').toBe('');
        expect(visit).toHaveBeenCalledOnce();
    });

    it('remembers no query of a table that keeps none, nor of one with a default view', () => {
        window.history.replaceState(null, '', '/admin/posts?search=rust');
        rememberQuery('list', owner, '/admin/posts', 'search=go');
        stop = list({ resource: tableOf({ withoutQueryPersistence: true }) }).session.start();
        expect(remembered()).toBe('');
        stop();
        stop = list({ hasDefaultView: true }).session.start();
        expect(remembered()).toBe('');
        expect(visit).not.toHaveBeenCalled();
    });
});

describe('shownTab', () => {
    it("is the query's, the table's default or its first", () => {
        const table = { tabs: [{ name: 'all' }, { name: 'drafts' }] } as unknown as Table;
        expect(shownTab(table, query)).toBe('all');
        expect(shownTab({ ...table, defaultTab: 'drafts' }, query)).toBe('drafts');
        expect(shownTab(table, { ...query, tab: 'trash' })).toBe('trash');
        expect(shownTab({ ...table, tabs: [] }, query)).toBeUndefined();
    });
});

describe('carriedList', () => {
    const resource = tableOf({
        tabs: [{ name: 'all' }, { name: 'pending' }],
        filters: [{ name: 'status', default: 'ready' }],
    });

    it('is what the list shows, without its page', () => {
        const shown = {
            ...query,
            tab: 'pending',
            search: 'rust',
            sort: [{ name: 'title', descending: true }],
            page: 3,
        };
        expect([
            ...new URLSearchParams(carriedList(resource, { ...shown, filters: { status: ['draft', 'ready'] } })),
        ]).toEqual([
            ['search', 'rust'],
            ['sort', '-title'],
            ['tab', 'pending'],
            ['filter[status][]', 'draft'],
            ['filter[status][]', 'ready'],
        ]);
        expect(carriedList(resource, shown), 'the user cleared the filter').toContain('filter[]=');
    });

    it('names the lens, and is empty for a list as it opens', () => {
        expect(carriedList({ ...tableOf({}), lens: 'stale' }, query)).toBe('lens=stale');
        expect(carriedList(tableOf({}), query)).toBe('');
    });

    it('is none of a resource whose records lead to no other', () => {
        expect(carriedList({ ...resource, withoutRecordNavigation: true }, query)).toBeUndefined();
    });
});

describe('widgetListUrl', () => {
    const resource = tableOf({ tabs: [{ name: 'all' }, { name: 'pending' }], filters: [{ name: 'status' }] });
    const data = (more: Partial<TableWidgetData>) => ({ resource, query, ...more }) as TableWidgetData;

    it('opens the list on what the widget shows, from its first page', () => {
        const shown = { ...query, tab: 'pending', search: 'rust', filters: { status: 'draft' }, page: 3, perPage: 5 };
        expect(decodeURIComponent(widgetListUrl(data({ listUrl: '/admin/posts', query: shown }))!)).toBe(
            '/admin/posts?search=rust&tab=pending&filter[status]=draft',
        );
    });

    it('is none for a widget whose list cannot show the same records', () => {
        expect(widgetListUrl(data({}))).toBeUndefined();
    });
});
