import type { Paginator, Resource, TableQuery } from '@halogenhq/core';
import { http, type HttpClient } from '@inertiajs/core';
import { fireEvent, waitFor, within } from '@testing-library/dom';
import { afterEach, beforeEach, describe, expect, it } from 'vitest';
import { choose, find, message, recordVisits, stage, type Visit } from './harness';
import { posts, records, row } from './posts';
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
// server for, as the query string that the contract's grammar reads, and what the selection runs a bulk action on, as
// a `BulkActionRun`. The page has no server, so the suite reads the visits that the panel asks Inertia's router for,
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
                await scene.show(calendar);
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
                expect(write.data).toMatchObject({
                    value: '2026-12-30T09:15:00.000Z',
                    end: '2026-12-30T10:15:00.000Z',
                });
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
