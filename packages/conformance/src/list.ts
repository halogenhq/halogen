import type { Paginator, Resource, TableQuery } from '@halogenhq/core';
import { ROW_PROPS } from '@halogenhq/core/table';
import { http, type HttpClient } from '@inertiajs/core';
import { fireEvent, screen, waitFor, within } from '@testing-library/dom';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { choose, click, find, get, message, recordVisits, settle, stage, type Visit } from './harness';
import { posts, records, row } from './posts';
import type { SceneProps } from './case.gen';
import type { ListScene, Mount } from './scene';

// A list that searches, filters, has tabs, two page sizes and a bulk action.
const searched: Resource = {
    ...posts,
    table: {
        ...posts.table,
        searchable: true,
        searchDebounce: 100,
        filters: [{ component: 'QueryFilter', name: 'mine', label: 'Mine' }],
        filtersLayout: 'aboveContent',
        tabs: [
            { name: 'all', label: 'All' },
            { name: 'drafts', label: 'Drafts' },
        ],
        toolbarActions: [{ name: 'archive', label: 'Archive', requiresConfirmation: false }],
        paginationPageOptions: [10, 25],
    },
};

// The first of three pages of ten, which the scene's three records stand for.
const firstPage: Omit<Paginator, 'data'> = {
    current_page: 1,
    last_page: 3,
    per_page: 10,
    total: 30,
    from: 1,
    to: 10,
    links: [],
    path: '/admin/posts',
    first_page_url: '/admin/posts?page=1',
    last_page_url: '/admin/posts?page=3',
    next_page_url: '/admin/posts?page=2',
    prev_page_url: null,
};

function list(query: Partial<TableQuery> = {}): ListScene {
    return { resource: searched, records, props: { query, paginator: firstPage } };
}

// The second page, which a change of the list's query leaves for the first.
const secondPage = list({ page: 2 });

// The list's props alone, under its own URL, keeping the page's state as the server's answer replaces them.
function expectListVisit(visit: Visit | undefined): asserts visit is Visit {
    expect(visit, 'the list visits its URL').toBeDefined();
    expect([visit!.method, visit!.path]).toEqual(['get', '/admin/posts']);
    expect(visit!.options.preserveState, "the page keeps its components' state").toBe(true);
    expect(visit!.options.only, "the server answers the list's props alone").toContain('records');
}

const board: ListScene = {
    resource: { ...searched, table: { ...searched.table, board: { column: 'status' } } },
    records,
    props: {
        query: { layout: 'board' },
        boardColumns: [
            { value: 'draft', label: 'Draft', total: 2 },
            { value: 'review', label: 'In review', total: 0 },
            { value: 'published', label: 'Published', total: 1 },
        ],
    },
};

// A week whose event runs from nine to ten.
const calendar: ListScene = {
    resource: {
        ...posts,
        table: { ...posts.table, calendar: { start: 'starts_at', end: 'ends_at', defaultView: 'week' } },
    },
    records: [{ ...records[0], starts_at: '2026-12-30T09:00:00Z', ends_at: '2026-12-30T10:00:00Z' }],
    props: { query: { layout: 'calendar', calendar: 'week', date: '2026-12-30' } },
};

// A day whose record runs from nine to ten in the first of two rows.
const planner: ListScene = {
    resource: {
        ...posts,
        table: { ...posts.table, planner: { start: 'starts_at', end: 'ends_at', row: 'author_id' } },
    },
    records: [{ ...records[0], starts_at: '2026-12-30T09:00:00Z', ends_at: '2026-12-30T10:00:00Z', author_id: 3 }],
    props: {
        query: { layout: 'planner', planner: 'day', date: '2026-12-30' },
        plannerRows: [
            { value: '3', label: 'Ada Lovelace' },
            { value: '4', label: 'Grace Hopper' },
        ],
    },
};

async function event(title: string): Promise<HTMLElement> {
    const [text] = await find({ text: title });
    return text.closest<HTMLElement>('a, [role="button"]')!;
}

async function selectRow(title: string) {
    fireEvent.click(within(await row(title)).getByRole('checkbox'));
}

async function selectPage() {
    const [page] = await find({ role: 'checkbox', name: { message: 'table.selection.select_page' } });
    fireEvent.click(page);
}

// Offered once the whole page is selected, while the list matches more.
async function selectAll() {
    const [all] = await find({
        role: 'button',
        name: { message: 'table.selection.select_all', replace: { count: '30' } },
    });
    fireEvent.click(all);
}

async function selectionBar(): Promise<HTMLElement> {
    const [bar] = await find({ role: 'region', name: { message: 'table.selection.bar', replace: { label: 'posts' } } });
    return bar;
}

function isChecked(checkbox: HTMLElement): boolean {
    return checkbox instanceof HTMLInputElement ? checkbox.checked : checkbox.getAttribute('aria-checked') === 'true';
}

function counted(count: number): string {
    return message({ message: 'table.records', replace: { count: String(count), label: 'posts' } });
}

export type ListOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for each part of a list's query and selection: what each change of the query asks the
// server for, as the query string that the contract's grammar reads, what the browser remembers of it, what a list
// without a record offers, what a cell's write reloads, and what the selection runs a bulk action on, as a
// `BulkActionRun`. The page has no server, so the suite reads the visits that the panel asks Inertia's router for,
// which every renderer's adapter shares. Each test fails as `runCorpus`'s do, on a console error or an axe violation.
export function runList({ mount }: ListOptions): void {
    describe('a list', { timeout: 20_000 }, () => {
        const scene = stage(mount);
        const visits = recordVisits();
        let client: HttpClient;
        beforeEach(() => {
            client = http.getClient();
            http.setClient({ request: () => Promise.resolve({ status: 200, data: '[]', headers: {} }) });
        });
        afterEach(() => http.setClient(client));

        describe('its query', () => {
            it("sorts by a sortable column's header, from the first page, reloading the list's props alone", async () => {
                await scene.show(secondPage);
                const [header] = await find({ role: 'columnheader', name: 'Title' });
                expect(header.getAttribute('aria-sort'), 'a sortable header says how it sorts').toBe('none');
                fireEvent.click(within(header).getByRole('button'));
                await waitFor(() => expect(visits).toHaveLength(1));
                const [visit] = visits;
                expectListVisit(visit);
                expect(visit.query.get('sort')).toBe('title');
                expect(visit.query.has('page'), 'a new order starts from the first page').toBe(false);
                await scene.audit();
            });

            it('sorts the other way by the header of the column that it sorts by', async () => {
                await scene.show(list({ sort: [{ name: 'title', descending: false }] }));
                const [header] = await find({ role: 'columnheader', name: 'Title' });
                expect(header.getAttribute('aria-sort')).toBe('ascending');
                fireEvent.click(within(header).getByRole('button'));
                await waitFor(() => expect(visits).toHaveLength(1));
                expectListVisit(visits[0]);
                expect(visits[0].query.get('sort')).toBe('-title');
                await scene.audit();
            });

            it('searches once the input is still, from the first page', async () => {
                await scene.show(secondPage);
                const [input] = await find({ role: 'textbox', name: { message: 'table.search' } });
                fireEvent.input(input, { target: { value: 'rust' } });
                expect(visits, 'the search waits for the input to be still').toEqual([]);
                await waitFor(() => expect(visits).toHaveLength(1));
                expectListVisit(visits[0]);
                expect(visits[0].query.get('search')).toBe('rust');
                expect(visits[0].query.has('page')).toBe(false);
                await scene.audit();
            });

            it('turns to the next page, and to a page size from the first page', async () => {
                await scene.show(list());
                const [next] = await find({ role: 'button', name: { message: 'table.pagination.next' } });
                fireEvent.click(next);
                await waitFor(() => expect(visits).toHaveLength(1));
                expectListVisit(visits[0]);
                expect(visits[0].query.get('page')).toBe('2');

                await choose({ message: 'table.pagination.per_page' }, '25');
                await waitFor(() => expect(visits).toHaveLength(2));
                expectListVisit(visits[1]);
                expect(visits[1].query.get('per_page')).toBe('25');
                expect(visits[1].query.has('page')).toBe(false);
                await scene.audit();
            });

            it('opens a tab, from the first page', async () => {
                await scene.show(secondPage);
                const [tab] = await find({ role: 'tab', name: 'Drafts' });
                fireEvent.click(tab);
                await waitFor(() => expect(visits).toHaveLength(1));
                expectListVisit(visits[0]);
                expect(visits[0].query.get('tab')).toBe('drafts');
                expect(visits[0].query.has('page')).toBe(false);
                await scene.audit();
            });

            it('filters as a filter beside the list changes, from the first page', async () => {
                await scene.show(secondPage);
                const [mine] = await find({ label: 'Mine' });
                fireEvent.click(mine);
                await waitFor(() => expect(visits).toHaveLength(1));
                expectListVisit(visits[0]);
                expect(visits[0].query.get('filter[mine]')).toBe('1');
                expect(visits[0].query.has('page')).toBe(false);
                await scene.audit();
            });

            it('adds a change to the one whose records are still on their way', async () => {
                await scene.show(secondPage);
                const start = async () => {
                    visits.at(-1)!.options.onStart?.({} as never);
                    await settle();
                };
                const mine = async () => (await find({ label: 'Mine' }))[0];
                fireEvent.click(await mine());
                await waitFor(() => expect(visits).toHaveLength(1));
                await start();
                const [input] = await find({ role: 'textbox', name: { message: 'table.search' } });
                fireEvent.input(input, { target: { value: 'rust' } });
                await waitFor(() => expect(visits).toHaveLength(2));
                await start();
                await click(await get('button', 'Title'));
                await waitFor(() => expect(visits).toHaveLength(3));
                const { query } = visits[2];
                expect(['filter[mine]', 'search', 'sort', 'page'].map((name) => query.get(name))).toEqual([
                    '1',
                    'rust',
                    'title',
                    null,
                ]);
                expect(isChecked(await mine()), 'the filter shows what the list was asked for').toBe(true);
            });

            it('marks its tab and its sort from the click, and takes the mark back when the visit fails', async () => {
                await scene.show(list());
                const isSelected = (name: string) => screen.getByRole('tab', { name }).getAttribute('aria-selected');
                const tabs = () => [isSelected('All'), isSelected('Drafts')];
                const start = async () => {
                    visits.at(-1)!.options.onStart?.({} as never);
                    await settle();
                };
                const fail = async () => {
                    visits.at(-1)!.options.onFinish?.({} as never);
                    await settle();
                };
                await click(await get('tab', 'Drafts'));
                await start();
                expect(tabs()).toEqual(['false', 'true']);
                await fail();
                expect(tabs()).toEqual(['true', 'false']);

                const sort = () => screen.getByRole('columnheader', { name: /Title/ }).getAttribute('aria-sort');
                await click(await get('button', 'Title'));
                await start();
                expect(sort()).toBe('ascending');
                await fail();
                expect(sort()).toBe('none');
            });
        });

        describe('its query in the browser', () => {
            const key = 'halogen:list:guest:/admin/posts';
            const arriveAt = (url: string) => history.replaceState(null, '', url);
            const asked = () => visits.map(({ path, query }) => decodeURIComponent(`${path}?${query}`));
            afterEach(() => {
                localStorage.clear();
                arriveAt('/');
            });

            it('is the last one that the list showed, which a link that carries one visits nothing for', async () => {
                localStorage.setItem(key, 'search=rust');
                for (const query of ['search=rust', 'tab=drafts']) {
                    arriveAt(`/admin/posts?${query}`);
                    await scene.show(list());
                    expect(asked()).toEqual([]);
                    expect(localStorage.getItem(key)).toBe(query);
                    await scene.clear();
                }
            });

            it('comes back on the bare list, once', async () => {
                localStorage.setItem(key, 'search=rust');
                arriveAt('/admin/posts');
                await scene.show(list());
                expect(asked()).toEqual(['/admin/posts?search=rust']);
                expect(localStorage.getItem(key)).toBe('search=rust');
            });

            it('is forgotten by a list that keeps none', async () => {
                localStorage.setItem(key, 'search=ada%40example.com');
                arriveAt('/admin/posts');
                const table = { ...searched.table, withoutQueryPersistence: true };
                await scene.show({ ...list(), resource: { ...searched, table } });
                expect(asked()).toEqual([]);
                expect(localStorage.getItem(key)).toBeNull();
            });
        });

        describe('without a record', () => {
            const newPost = () => screen.queryAllByRole('link', { name: 'New post' });
            const tool = (role: string, name: string) => screen.queryByRole(role, { name });
            const status = { component: 'SelectFilter', name: 'status', label: 'Status', options: { ready: 'Ready' } };
            const trashed = { component: 'TrashedFilter', name: 'trashed', label: 'Deleted records' };
            const show = async (table: object = {}, props: SceneProps = {}, more: object = {}) => {
                const resource = {
                    ...posts,
                    table: { ...posts.table, searchable: true, ...table },
                } as unknown as Resource;
                await scene.show({ resourcePage: 'index', resource, records: [], headerActions: [], props, ...more });
            };
            const { tabs } = searched.table;

            it('offers one New button, and no search, filter or Display', async () => {
                await show({ filters: [status] });
                await find({ text: 'No posts yet' });
                await find({ text: 'Posts you add are listed here.' });
                expect(newPost().map((link) => new URL((link as HTMLAnchorElement).href).pathname)).toEqual([
                    '/admin/posts/create',
                ]);
                expect(tool('textbox', 'Search')).toBeNull();
                expect(tool('button', 'Display')).toBeNull();
                expect(tool('button', 'Filters')).toBeNull();
                await scene.audit();
                await scene.clear();
                await show({}, {}, { simple: true });
                await find({ text: 'No posts yet' });
                expect(newPost().map((link) => link.getAttribute('href'))).toEqual([
                    expect.stringContaining('create=1'),
                ]);
            });

            it('says no more than that to a user who may not create one', async () => {
                await show({}, { page: { canCreate: false } });
                await find({ text: 'No posts yet' });
                expect(screen.queryByText('Posts you add are listed here.')).toBeNull();
                expect(newPost()).toEqual([]);
            });

            it('offers the actions that its table names', async () => {
                const action = (name: string, label: string) => ({ name, label, requiresConfirmation: false });
                const headerActions = [action('sync', 'Sync partner feed'), action('other', 'Other')];
                await show({ emptyStateActions: ['sync'] }, {}, { headerActions });
                const [says] = await find({ text: 'No posts yet' });
                const empty = within(says.closest<HTMLElement>('[data-halogen-empty-state]')!);
                await empty.findByRole('button', { name: 'Sync partner feed' });
                expect(empty.queryByRole('button', { name: 'Other' })).toBeNull();
            });

            it('keeps the way to a tab, the trash and a saved view', async () => {
                const state = { query: 'search=rust', layout: null };
                const mine = { id: 'mine', name: 'Mine', shared: false, isOwn: true, isDefault: false, state };
                await show({ tabs, filters: [trashed] }, { savedViews: { canShare: false, views: [mine] } });
                await get('tab', 'Drafts');
                await get('button', 'Filters');
                await get('button', 'Views');
                expect(tool('textbox', 'Search')).toBeNull();
                expect(tool('button', 'Display')).toBeNull();
                await scene.clear();
                await show({ tabs }, { savedViews: { canShare: false, views: [] } });
                await get('tab', 'Drafts');
                expect(tool('button', 'Views')).toBeNull();
            });

            it('names the tab that holds none, unless the list opens on it, and keeps its search', async () => {
                await show({ tabs }, { query: { tab: 'drafts' } });
                await find({ text: 'No posts in Drafts' });
                await get('textbox', 'Search');
                await scene.clear();
                await show({ tabs });
                await find({ text: 'No posts' });
            });

            it('says that there is none under the filters that it opens with', async () => {
                const filters = [{ ...status, default: 'ready' }];
                await show({ filters }, { query: { filters: { status: 'ready' } } });
                await find({ text: 'No posts' });
            });

            it('keeps the header over a search that found none, and offers to clear it', async () => {
                await show({}, { query: { search: 'nothing' } });
                await find({ text: 'No posts match' });
                await get('columnheader', 'Title');
                await click(await get('button', 'Clear search and filters'));
                expect(visits).toHaveLength(1);
                expect(visits[0].query.get('search') ?? '').toBe('');
                await scene.audit();
            });
        });

        describe('that the user edits', () => {
            it('loads the page again after a cell’s write', async () => {
                const featured = {
                    ...posts.table.columns[0],
                    component: 'ToggleColumn',
                    name: 'featured',
                    label: 'Featured',
                };
                const table = { ...posts.table, columns: [posts.table.columns[0], featured] };
                const rows = records.map((record) => ({ ...record, featured: false }));
                const props = { page: { recordVersions: { '1': '"v3"' } } };
                const resource = { ...posts, table } as Resource;
                await scene.show({ resourcePage: 'index', resource, records: rows, headerActions: [], props });
                const first = within(await row('Rust in production'));
                await click(await first.findByRole('switch', { name: 'Featured' }));
                await waitFor(() => expect(visits).toHaveLength(1));
                const [{ method, path, data, options }] = visits;
                expect([method, path]).toEqual(['patch', '/admin/posts/1/columns/featured']);
                expect(data).toEqual({ value: true });
                expect(options.headers).toEqual({ 'If-Match': '"v3"' });
                expect(options).not.toHaveProperty('only');
                expect(options).not.toHaveProperty('preserveUrl');
            });

            it('loads the written row alone where it scrolls infinitely, under the address that the page shows', async () => {
                const featured = {
                    ...posts.table.columns[0],
                    component: 'ToggleColumn',
                    name: 'featured',
                    label: 'Featured',
                };
                const table = { ...posts.table, infiniteScroll: true, columns: [posts.table.columns[0], featured] };
                const rows = records.map((record) => ({ ...record, featured: false }));
                await scene.show({ resource: { ...posts, table } as Resource, records: rows });
                const first = within(await row('Rust in production'));
                await click(await first.findByRole('switch', { name: 'Featured' }));
                await waitFor(() => expect(visits).toHaveLength(1));
                expect(visits[0].options).toMatchObject({ only: ROW_PROPS, preserveUrl: true });
            });
        });

        describe('its board', () => {
            it('is one tab stop, whose arrows move between the cards and past an empty column', async () => {
                await scene.show(board);
                const first = await row('Async traits');
                const cards = [first, await row('Zero-cost futures'), await row('Rust in production')];
                await waitFor(() => expect(cards.map(({ tabIndex }) => tabIndex)).toEqual([0, -1, -1]));
                const controls = (card: HTMLElement) => within(card).getAllByRole('checkbox');
                expect(controls(cards[0])[0].tabIndex, "Tab goes on to the card's own controls").toBe(0);
                expect(controls(cards[1])[0].tabIndex, "but not to another card's").toBe(-1);

                first.focus();
                for (const [key, card] of [
                    ['ArrowDown', cards[1]],
                    ['ArrowRight', cards[2]],
                    ['ArrowLeft', cards[0]],
                    ['End', cards[1]],
                ] as const) {
                    fireEvent.keyDown(document.activeElement!, { key, code: key });
                    expect(document.activeElement, `${key} moves the focus`).toBe(card);
                }
                await waitFor(() => expect(cards.map(({ tabIndex }) => tabIndex)).toEqual([-1, 0, -1]));

                fireEvent.keyDown(cards[1], { key: ' ', code: 'Space' });
                await waitFor(() => expect(isChecked(controls(cards[1])[0]), 'Space selects the card').toBe(true));
                await scene.audit();
            });
        });

        describe('its calendar', () => {
            it('draws an event wherever the arrows move it, back on Escape, and writes where the user drops it', async () => {
                const props = { ...calendar.props, page: { recordVersions: { '1': '"v3"' } } };
                await scene.show({ ...calendar, resourcePage: 'index', headerActions: [], props });
                const starts = (time: string) =>
                    waitFor(async () => expect((await event('Rust in production')).textContent).toContain(time));
                // The calendar prevents the default of each key that it takes, once it listens for it.
                const press = (key: string) =>
                    waitFor(() => expect(fireEvent.keyDown(document.activeElement!, { key }), key).toBe(false));
                const grab = async () => {
                    (await event('Rust in production')).focus();
                    await press(' ');
                };
                await starts('9:00');
                await grab();
                await press('ArrowDown');
                await starts('9:15');
                await press('ArrowDown');
                await starts('9:30');
                await press('Escape');
                await starts('9:00');
                expect(visits, 'Escape writes nothing').toEqual([]);

                await grab();
                await press('ArrowDown');
                await starts('9:15');
                await press('Enter');
                await waitFor(() => expect(visits).toHaveLength(1));
                const [write] = visits;
                expect([write.method, write.path]).toEqual(['patch', '/admin/posts/1/columns/starts_at']);
                expect(write.data).toEqual({ value: '2026-12-30T09:15:00.000Z', end: '2026-12-30T10:15:00.000Z' });
                expect(write.options.headers).toEqual({ 'If-Match': '"v3"' });
                await scene.audit();
            });
        });

        describe('its planner', () => {
            it('moves a record to another time and another row from the keyboard, and writes both at once', async () => {
                const props = { ...planner.props, page: { recordVersions: { '1': '"v3"' } } };
                await scene.show({ ...planner, resourcePage: 'index', headerActions: [], props });
                const stands = (...words: string[]) =>
                    waitFor(async () => {
                        const name = (await event('Rust in production')).getAttribute('aria-label');
                        for (const word of words) expect(name).toContain(word);
                    });
                // The planner prevents the default of each key that it takes.
                const press = (key: string) =>
                    waitFor(() => expect(fireEvent.keyDown(document.activeElement!, { key }), key).toBe(false));
                const grab = async () => {
                    (await event('Rust in production')).focus();
                    await press(' ');
                };
                await stands('Ada Lovelace', '9:00');
                await grab();
                await press('ArrowRight');
                await stands('9:15');
                await press('ArrowDown');
                await stands('Grace Hopper', '9:15');
                await press('Escape');
                await stands('Ada Lovelace', '9:00');
                expect(visits, 'Escape writes nothing').toEqual([]);

                await grab();
                await press('ArrowRight');
                await press('ArrowDown');
                await stands('Grace Hopper', '9:15');
                await press('Enter');
                await waitFor(() => expect(visits).toHaveLength(1));
                const [write] = visits;
                expect([write.method, write.path]).toEqual(['patch', '/admin/posts/1/columns/starts_at']);
                expect(write.data).toEqual({
                    value: '2026-12-30T09:15:00.000Z',
                    end: '2026-12-30T10:15:00.000Z',
                    row: '4',
                });
                expect(write.options.headers).toEqual({ 'If-Match': '"v3"' });
                await scene.audit();
            });
        });

        describe('its selection', () => {
            it('counts the selected rows, the page and every matching record but those deselected since', async () => {
                await scene.show(list());
                await selectRow('Rust in production');
                const bar = await selectionBar();
                const count = (text: string) => within(bar).findByText(text, undefined, { timeout: 5000 });
                const one = message({ message: 'table.selection.count', replace: { count: '1' } });
                await count(one);
                // The bar's own status comes with its text, which a screen reader doesn't say.
                const isSaid = (status: Element) => !bar.contains(status) && status.textContent === one;
                await waitFor(() => expect(within(document.body).getAllByRole('status').some(isSaid)).toBe(true));

                await selectPage();
                await count(message({ message: 'table.selection.count', replace: { count: '3' } }));

                await selectAll();
                await count(message({ message: 'table.selection.all_matching', replace: { records: counted(30) } }));

                await selectRow('Async traits');
                await count(
                    message({
                        message: 'table.selection.all_matching_except',
                        replace: { count: '29', records: counted(30) },
                    }),
                );
                await scene.audit();
            });

            it('runs a bulk action on the keys of the rows selected, in the order the user selected them', async () => {
                await scene.show(list());
                await selectRow('Zero-cost futures');
                await selectRow('Rust in production');
                fireEvent.click(within(await selectionBar()).getByRole('button', { name: 'Archive' }));
                await waitFor(() => expect(visits).toHaveLength(1));
                const [run] = visits;
                expect([run.method, run.path]).toEqual(['post', '/admin/posts/bulk-actions/archive']);
                expect(run.data).toEqual({ keys: ['3', '1'], input: {} });
                await scene.audit();
            });

            it("runs a bulk action on every record that the list's search, filters and tab match, but those deselected", async () => {
                await scene.show(list({ search: 'rust', tab: 'drafts', filters: { mine: '1' } }));
                await selectPage();
                await selectAll();
                await selectRow('Async traits');
                fireEvent.click(within(await selectionBar()).getByRole('button', { name: 'Archive' }));
                await waitFor(() => expect(visits).toHaveLength(1));
                const [run] = visits;
                expect([run.method, run.path]).toEqual(['post', '/admin/posts/bulk-actions/archive']);
                expect(Object.fromEntries(run.query)).toEqual({ search: 'rust', tab: 'drafts', 'filter[mine]': '1' });
                expect(run.data).toEqual({ all: true, except: ['2'], input: {} });
                await scene.audit();
            });

            it('clears the selection, which takes its bar away', async () => {
                await scene.show(list());
                await selectRow('Rust in production');
                const bar = await selectionBar();
                fireEvent.click(
                    within(bar).getByRole('button', { name: message({ message: 'table.selection.clear' }) }),
                );
                await waitFor(() => expect(bar.isConnected).toBe(false));
                expect(isChecked(within(await row('Rust in production')).getByRole('checkbox'))).toBe(false);
                expect(visits, "the selection is the browser's alone").toEqual([]);
                await scene.audit();
            });
        });
    });
}
