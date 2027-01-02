import {
    RECORDS_CHANGED,
    type Paginator,
    type Resource,
    type ResourceRecord,
    type SavedView,
    type SavedViews,
    type TableQuery,
} from '@halogenhq/core';
import { contextOffers } from '@halogenhq/core/assistant-context';
import { router } from '@inertiajs/core';
import { fireEvent, screen, waitFor, within } from '@testing-library/dom';
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { SceneProps } from './case.gen';
import {
    blur,
    click,
    described,
    find,
    focus,
    get,
    press,
    recordVisits,
    said,
    server,
    settle,
    stage,
    tabTo,
    type,
    withoutAnimations,
} from './harness';
import { posts, records, row } from './posts';
import type { Mount } from './scene';

const column = (name: string, label: string, more: object = {}) => ({
    component: 'TextColumn',
    name,
    label,
    sortable: false,
    searchable: false,
    toggleable: false,
    ...more,
});
const title = column('title', 'Title');
const status = column('status', 'Status');
const sortable = [column('title', 'Title', { sortable: true }), column('status', 'Status', { sortable: true })];
const edit = { type: 'action', name: 'edit', label: 'Edit', isBuiltin: true };
const remove = { type: 'action', name: 'delete', label: 'Delete', isBuiltin: true };

const stages = {
    component: 'SelectFilter',
    name: 'stage',
    label: 'Stage',
    multiple: true,
    options: { pitch: 'Pitch', ready: 'Ready', published: 'Published' },
};
const featured = { component: 'TernaryFilter', name: 'featured', label: 'Featured' };
const flag = (name: string, label: string) => ({ component: 'QueryFilter', name, label });

const page = (more: Partial<Omit<Paginator, 'data'>>): Omit<Paginator, 'data'> => ({
    current_page: 1,
    last_page: 1,
    per_page: 10,
    total: 3,
    from: 1,
    to: 3,
    links: [],
    path: '/admin/posts',
    first_page_url: '/admin/posts?page=1',
    last_page_url: '/admin/posts?page=1',
    next_page_url: null,
    prev_page_url: null,
    ...more,
});

const byStatus = {
    query: { group: { name: 'status', descending: false } },
    groups: [
        { key: 'published', title: 'Published', start: 0, count: 1 },
        { key: 'draft', title: 'Draft', start: 1, count: 2 },
    ],
};

const table = () => get('table');
const headers = async () => within(await table()).queryAllByRole('columnheader');
const labels = async () => (await headers()).map(said);
const push = async (name: string | RegExp) => click(await get('button', name));
const choose = async (record: string, action: string) => {
    await push(`Open actions for ${record}`);
    await click(await get('menuitem', action));
};
const warned = (text: string) => waitFor(() => expect(said(screen.getByRole('alert'))).toBe(text));
const select = async (record: string) => click(within(await row(record)).getByRole('checkbox'));
const selected = () =>
    screen
        .getAllByRole('checkbox', { checked: true })
        .map((checkbox) => checkbox.getAttribute('aria-label') ?? '')
        .filter((name) => name !== 'Select page');
const search = () => get<HTMLInputElement>('textbox', 'Search');
const bar = () => get('region', 'Selected posts');
const link = (element: HTMLElement) => {
    const href = element.getAttribute('href') ?? '';
    return href.replace(location.origin, '');
};

export type TableOptions = {
    // Renders each case's scene.
    mount: Mount;
};

// Registers a Vitest test for each part of a list's table: its rows and their links, its header, filters, groups,
// pages and selection, and the list of a phone. The suite reads the visits that the panel asks Inertia's router for, and
// fails as `runCorpus` does, on a console error or an axe violation.
export function runTable({ mount }: TableOptions): void {
    describe("a list's table", { timeout: 20_000 }, () => {
        const scene = stage(mount);
        const visits = recordVisits();
        const { answers, holds, requests } = server();
        const query = () => Object.fromEntries(visits.at(-1)?.query ?? []);
        const filtered = () =>
            Object.fromEntries(Object.entries(query()).filter(([name]) => name.startsWith('filter')));

        // The browser keeps a list's query, layout and polling, which no test shares with the next.
        afterEach(() => localStorage.clear());

        const show = async (
            shown: object = {},
            { rows = records, ...props }: SceneProps & { rows?: ResourceRecord[] } = {},
        ) => {
            const resource = {
                ...posts,
                table: { ...posts.table, columns: [title, status], ...shown },
            } as unknown as Resource;
            await scene.show({ resourcePage: 'index', resource, records: rows, headerActions: [], props });
        };
        const onPhone = () => vi.spyOn(window, 'innerWidth', 'get').mockReturnValue(390);
        const queried = (query: Partial<TableQuery>): SceneProps => ({ query });

        describe('its rows', () => {
            it("link to the record's page with the list that the page shows, as their Edit does", async () => {
                const recordActions = {
                    '1': { edit: { url: '/admin/posts/1/edit' } },
                    '2': { edit: { url: '/elsewhere' } },
                    '3': { edit: {} },
                };
                const shown = { ...queried({ search: 'rust' }), page: { recordActions } };
                await show({ recordActions: [edit] }, shown);
                await row('Rust in production');
                await scene.audit();
                const editing = async (title: string) => {
                    await push(`Open actions for ${title}`);
                    const url = link(await get('menuitem', 'Edit'));
                    await press(document.activeElement!, 'Escape');
                    await waitFor(() => expect(screen.queryByRole('menu')).toBeNull());
                    return url;
                };
                expect(await editing('Rust in production')).toBe('/admin/posts/1/edit?list=search%3Drust');
                expect(await editing('Async traits')).toBe('/elsewhere');
                expect(link(await get('link', 'Rust in production'))).toContain('?list=search%3Drust');
                await scene.clear();
                await show({ recordActions: [edit], recordClick: 'select' }, shown);
                await table();
                expect(screen.queryByRole('link', { name: 'Rust in production' })).toBeNull();
            });

            it('are headed by their title, which names their controls', async () => {
                await show({ recordActions: [edit], toolbarActions: [remove] });
                const first = within(await row('Rust in production'));
                first.getByRole('rowheader', { name: 'Rust in production' });
                first.getByRole('checkbox', { name: 'Select Rust in production' });
                first.getByRole('button', { name: 'Open actions for Rust in production' });
            });

            it('say a title whole in a tooltip while the column cuts it', async () => {
                vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(192);
                vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockImplementation(function (this: HTMLElement) {
                    return this.textContent?.startsWith('Rust') ? 240 : 0;
                });
                await show();
                const cut = async (title: string) => (await get('link', title)).querySelector('[aria-labelledby]');
                expect(await cut('Async traits')).toBeNull();
                const title = (await cut('Rust in production'))!;
                fireEvent.pointerOver(title);
                fireEvent.pointerEnter(title);
                expect(said(await screen.findByRole('tooltip', { hidden: true }))).toBe('Rust in production');
            });

            it('keep their link in the next column where the title links to a URL of its own', async () => {
                const url = 'https://partners.example/rust';
                await show({}, { rows: [{ ...records[0], $cells: { title: { url } } }] });
                const first = within(await row('Rust in production'));
                expect(link(first.getByRole('link', { name: 'Rust in production' }))).toBe(url);
                expect(link(first.getByRole('link', { name: 'published' }))).toMatch(/^\/admin\/posts\/1/);
                await scene.clear();
                await show({ columns: [{ ...title, copyable: true }, status] });
                const copied = within(await row('Rust in production'));
                expect(copied.queryByRole('link', { name: 'Rust in production' })).toBeNull();
                expect(link(copied.getByRole('link', { name: 'published' }))).toMatch(/^\/admin\/posts\/1/);
            });

            it('keep their link on a title whose URL has a scheme that the panel doesn’t link to', async () => {
                await show({}, { rows: [{ ...records[0], $cells: { title: { url: 'ftp://partners.example' } } }] });
                const title = within(await row('Rust in production')).getByRole('link', { name: 'Rust in production' });
                expect(link(title)).toMatch(/^\/admin\/posts\/1/);
            });

            it('lead to a modal over the list of a simple resource', async () => {
                const resource = { ...posts, table: { ...posts.table, columns: [title, status] } } as Resource;
                await scene.show({ resourcePage: 'index', resource, records, headerActions: [], simple: true });
                const first = within(await row('Rust in production'));
                const href = link(first.getByRole('link', { name: 'Rust in production' }));
                expect(new URL(href, location.origin).searchParams.get('edit')).toBe('1');
                expect(href).toMatch(/^\/admin\/posts\?/);
            });

            it('are selected on a click, for a table whose rows select', async () => {
                await show({ toolbarActions: [remove], recordClick: 'select' });
                await click(within(await row('Rust in production')).getByText('published'));
                expect(selected()).toEqual(['Select Rust in production']);
            });

            it('preview their record in a modal, which their title names from the first moment', async () => {
                holds();
                await show(
                    { recordClick: 'preview' },
                    { rows: [{ ...records[0], $title: 'Rust in production, by Linh Tran' }] },
                );
                await click(within(await row('Rust in production')).getByText('published'));
                await get('dialog', 'View Rust in production, by Linh Tran');
                expect(requests.map(({ url }) => url)).toEqual(['/admin/posts/1/record-view']);
            });

            it("open their record's Edit, or else its View, over its owner's page in a relation manager", async () => {
                holds();
                const view = { ...edit, name: 'view', label: 'View' };
                const create = { type: 'action', name: 'create', label: 'New', isBuiltin: true };
                const managed = async (recordActions: object[], more: object = {}) => {
                    await scene.clear();
                    const resource = { ...posts, table: { ...posts.table, recordActions, headerActions: [create] } };
                    await scene.show({ resource: { ...resource, ...more } as unknown as Resource, records, props: {} });
                    await click(within(await row('Async traits')).getByText('draft'));
                };
                await managed([view, edit]);
                await get('dialog', 'Edit Async traits');
                expect(requests.at(-1)?.url).toMatch(/\/relations\/posts\/2$/);
                await managed([view]);
                await get('dialog', 'View Async traits');
                await managed([]);
                expect(screen.queryByRole('dialog')).toBeNull();
                expect(screen.queryByRole('link', { name: 'Async traits' })).toBeNull();
            });

            it("show their related resource's infolist in the View of a relation manager", async () => {
                answers(() => ({
                    resource: {
                        ...posts,
                        infolist: {
                            columns: { default: 1 },
                            components: [{ component: 'TextEntry', name: 'body', label: 'Article' }],
                        },
                    },
                    record: { id: 2, title: 'Async traits', body: 'The whole draft' },
                    entryUrls: {},
                }));
                const recordActions = [{ ...edit, name: 'view', label: 'View' }];
                const headerActions = [{ type: 'action', name: 'create', label: 'New', isBuiltin: true }];
                const resource = { ...posts, table: { ...posts.table, recordActions, headerActions } };
                await scene.show({ resource: resource as unknown as Resource, records, props: {} });
                await click(within(await row('Async traits')).getByText('draft'));
                const dialog = await get('dialog', 'View Async traits');
                await find({ text: 'The whole draft' });
                expect(within(dialog).queryByRole('textbox')).toBeNull();
            });

            it("run a column's action from its value, which holds no link", async () => {
                const approve = { type: 'action', name: 'approve', label: 'Approve', requiresConfirmation: false };
                await show(
                    { columns: [title, { ...status, action: 'approve' }], recordActions: [approve] },
                    { page: { recordActions: { '1': { approve: {} }, '2': {}, '3': {} } } },
                );
                await push('published: Approve');
                expect(visits.map(({ method, path }) => [method, path])).toEqual([
                    ['post', '/admin/posts/1/actions/approve'],
                ]);
                expect(screen.getAllByRole('button', { name: /: Approve$/ })).toHaveLength(1);
            });

            it('expand to their expansion, whose entries load from the record as it expands', async () => {
                answers(() => ({ values: { body: 'The whole comment' }, urls: {} }));
                await show({ expansion: { components: [{ component: 'TextEntry', name: 'body', label: 'Comment' }] } });
                const toggle = await get('button', 'Show more of Rust in production');
                await click(toggle);
                expect(toggle.getAttribute('aria-expanded')).toBe('true');
                await find({ text: 'The whole comment' });
                expect(requests.map(({ url }) => url)).toEqual(['/admin/posts/1/expansion']);
                await scene.audit();
            });

            it.each(['table', 'cards'])(
                'run the shortcut of an action on the one in focus alone, in the %s',
                async (shown) => {
                    if (shown === 'cards') onPhone();
                    const archive = {
                        name: 'archive',
                        label: 'Archive',
                        requiresConfirmation: false,
                        keyBindings: 'a',
                    };
                    await show({ recordActions: [archive] });
                    for (const title of ['Rust in production', 'Async traits']) {
                        const record = await get('link', title);
                        await focus(record);
                        await press(record, 'a', { code: 'KeyA' });
                    }
                    const archived = ['/admin/posts/1/actions/archive', '/admin/posts/2/actions/archive'];
                    expect(visits.map(({ path }) => path)).toEqual(archived);
                    await blur(document.activeElement as HTMLElement);
                    await press(document.body, 'a', { code: 'KeyA' });
                    expect(visits).toHaveLength(2);
                },
            );

            it('take Enter in a cell down the column, and Shift+Enter up it, saving each cell as it is left', async () => {
                const minutes = column('minutes', 'Minutes', { component: 'TextInputColumn', type: 'number' });
                const rows = records.map((record) => ({ ...record, minutes: 5 }));
                await show({ columns: [title, minutes] }, { rows });
                const inputs = await screen.findAllByRole<HTMLInputElement>('spinbutton', { name: 'Minutes' });
                await focus(inputs[0]);
                await type(inputs[0], '7');
                await press(inputs[0], 'Enter');
                expect(document.activeElement).toBe(inputs[1]);
                await waitFor(() => expect(visits).toHaveLength(1));
                expect([visits[0].path, visits[0].data]).toEqual(['/admin/posts/1/columns/minutes', { value: 7 }]);
                await press(inputs[1], 'Enter');
                expect(document.activeElement).toBe(inputs[2]);
                await press(inputs[2], 'Enter');
                expect(document.activeElement, 'the last row keeps the focus').toBe(inputs[2]);
                await press(inputs[2], 'Enter', { shiftKey: true });
                expect(document.activeElement).toBe(inputs[1]);
                expect(visits, 'a cell left as it was writes nothing').toHaveLength(1);
            });

            it('disable the control of a cell that their record disables', async () => {
                const toggle = column('featured', 'Featured', { component: 'ToggleColumn' });
                const rows = records.map((record, index) => ({
                    ...record,
                    featured: false,
                    $cells: index === 1 ? { featured: { disabled: true } } : undefined,
                }));
                await show({ columns: [title, toggle] }, { rows });
                const switches = await screen.findAllByRole('switch', { name: 'Featured' });
                expect(switches.map((control) => control.getAttribute('aria-disabled') === 'true')).toEqual([
                    false,
                    true,
                    false,
                ]);
                await click(switches[1]);
                expect(visits).toEqual([]);
                await click(switches[0]);
                await waitFor(() => expect(visits).toHaveLength(1));
                const [write] = visits;
                expect([write.method, write.path]).toEqual(['patch', '/admin/posts/1/columns/featured']);
                expect(write.data).toMatchObject({ value: true });
            });
        });

        describe('its header', () => {
            it('groups its columns under a heading, and a column outside a group heads both rows', async () => {
                const heading = { heading: 'Moderation', description: 'What waits for a moderator.' };
                await show({ ...heading, columnGroups: [{ label: 'Publishing', columns: ['status'] }] });
                await get('heading', 'Moderation');
                await find({ text: 'What waits for a moderator.' });
                expect((await get('columnheader', 'Publishing')).getAttribute('colspan')).toBe('1');
                expect((await get('columnheader', 'Title')).getAttribute('rowspan')).toBe('2');
                await scene.audit();
                await scene.clear();
                await show({ columnGroups: [{ label: 'Publishing', columns: ['published_at'] }] });
                expect(within(await table()).getAllByRole('row'), 'the group has no column to head').toHaveLength(4);
                expect(await labels()).not.toContain('Publishing');
            });

            it('names the actions, before the checkboxes or the columns where the table says', async () => {
                const actions = { recordActions: [edit], toolbarActions: [remove] };
                const order = async (recordActionsPosition?: string) => {
                    await show({ ...actions, recordActionsPosition });
                    const at = (await labels()).indexOf('Actions');
                    await scene.clear();
                    return at;
                };
                expect([await order(), await order('beforeCells'), await order('beforeColumns')]).toEqual([3, 0, 1]);
                await show(actions, { page: { recordActions: {} } });
                expect(await labels(), 'no row has an action to show').not.toContain('Actions');
            });

            it('sorts, and adds the next level with a shift-click, numbering each', async () => {
                await show({ columns: sortable }, queried({ sort: [{ name: 'title', descending: true }] }));
                const byStatus = await get('button', /^Status/);
                await click(byStatus, { shiftKey: true });
                expect(query().sort).toBe('-title,status');
                await click(byStatus);
                expect(query().sort).toBe('status');
                await scene.clear();
                const sort = [
                    { name: 'status', descending: false },
                    { name: 'title', descending: true },
                ];
                await show({ columns: sortable }, queried({ sort }));
                expect((await get('columnheader', /^Status/)).getAttribute('aria-sort')).toBe('ascending');
                const second = await get('columnheader', /^Title/);
                expect(second.getAttribute('aria-sort')).toBe('none');
                expect(said(second)).toMatch(/^Title ?2$/);
            });

            it('marks the first level in a column that does not sort, and counts one that is hidden', async () => {
                const then = { name: 'title', descending: false };
                const [byTitle] = sortable;
                await show(
                    { columns: [byTitle, status] },
                    queried({ sort: [{ name: 'status', descending: true }, then] }),
                );
                const first = await get('columnheader', /^Status/);
                expect(first.getAttribute('aria-sort')).toBe('descending');
                expect(said(first)).toMatch(/^Status ?1$/);
                expect(within(first).queryByRole('button')).toBeNull();
                expect(said(await get('columnheader', /^Title/))).toMatch(/^Title ?2$/);
                await scene.clear();
                await show({ columns: [byTitle] }, queried({ sort: [{ name: 'stage', descending: false }, then] }));
                expect(said(await get('columnheader', /^Title/))).toMatch(/^Title ?2$/);
            });

            it('sorts a client-side table in the browser, showing the sort in the address alone', async () => {
                await show({ clientSide: true, withoutPagination: true, columns: sortable });
                await push(/^Title/);
                expect(vi.mocked(router.replace).mock.lastCall?.[0]).toMatchObject({
                    url: expect.stringContaining('sort=title'),
                });
                expect(visits).toEqual([]);
            });
        });

        describe('its search', () => {
            it('names the searched columns, and searches a column on its own once the input is still', async () => {
                const one = { ...status, searchableIndividually: true };
                const searched = { searchable: true, searchLabels: ['Title', 'Status'], searchDebounce: 100 };
                await show({ ...searched, columns: [title, one] }, queried({ search: 'rust' }));
                expect((await search()).placeholder).toBe('Search by Title or Status');
                await type(await get('textbox', 'Search by Status'), 'draft');
                expect(visits).toEqual([]);
                await waitFor(() =>
                    expect(query()).toMatchObject({ search: 'rust', 'search_columns[status]': 'draft' }),
                );
            });

            it('takes the focus on "/", and clears with Escape or its button', async () => {
                await show({ searchable: true }, queried({ search: 'rust' }));
                const input = await search();
                await press(document.body, '/', { code: 'Slash' });
                expect(document.activeElement).toBe(input);
                await press(input, 'Escape');
                expect(input.value).toBe('');
                await waitFor(() => expect(visits).toHaveLength(1));
                expect(query()).not.toHaveProperty('search');
                expect(screen.queryByRole('button', { name: 'Clear the search' })).toBeNull();
                await type(input, 'go');
                await push('Clear the search');
                expect([input.value, document.activeElement]).toEqual(['', input]);
            });

            it('waits for the input to lose the focus, for a table that asks', async () => {
                await show({ searchable: true, searchOnBlur: true });
                await type(await search(), 'async');
                expect(visits).toEqual([]);
                await blur(await search());
                expect(query().search).toBe('async');
            });

            it('searches a client-side table in the browser, folds accents, and counts what it leaves', async () => {
                const rows = [
                    { id: 1, title: 'Hà Nội meetup' },
                    { id: 2, title: 'Rust night' },
                ];
                const columns = [{ ...title, searchable: true }];
                await show({ clientSide: true, searchable: true, columns }, { rows, ...queried({ search: 'ha noi' }) });
                await row('Hà Nội meetup');
                expect(screen.queryByText('Rust night')).toBeNull();
                await find({ text: '1 post' });
                await type(await search(), 'rust');
                await waitFor(() =>
                    expect(vi.mocked(router.replace).mock.lastCall?.[0]).toMatchObject({
                        url: expect.stringContaining('search=rust'),
                    }),
                );
                expect([visits, requests], 'the browser asks for nothing').toEqual([[], []]);
            });

            it('sums up what the browser leaves of a client-side table, or its batch when there are more', async () => {
                const seats = column('capacity', 'Capacity', { summarizers: [{ kind: 'sum', label: 'Seats' }] });
                const rows = [
                    { id: 1, title: 'Hanoi hall', capacity: 120 },
                    { id: 2, title: 'Saigon loft', capacity: 40 },
                    { id: 3, title: 'Hanoi garage', capacity: 30 },
                ];
                const halls = { clientSide: true, columns: [{ ...title, searchable: true }, seats] };
                await show(halls, { rows, ...queried({ search: 'hanoi' }) });
                expect(said((await get('rowheader', 'All posts')).closest('tr'))).toContain('150');
                expect(screen.queryByRole('rowheader', { name: 'This page' })).toBeNull();
                await scene.clear();
                await show(halls, { rows, paginator: page({ next_page_url: '/admin/posts?page=2' }) });
                expect(said((await get('rowheader', 'This page')).closest('tr'))).toContain('190');
                expect(screen.queryByRole('rowheader', { name: 'All posts' })).toBeNull();
            });
        });

        describe('its filters', () => {
            const pitched = queried({ filters: { stage: ['pitch'] } });
            const open = async () => {
                // Disabled until its popup's code has loaded.
                await click(
                    await screen.findByRole('button', { name: /^Filters/, expanded: false }, { timeout: 5000 }),
                );
                return within(await get('dialog', 'Filters'));
            };
            const add = async (name: string) => {
                await push('Add filter');
                await click(await get('menuitem', name));
            };

            it('open under their heading, with a Reset while a filter filters the table', async () => {
                const dropdown = { filters: [stages, featured], filtersLayout: 'dropdown' };
                await show(dropdown, queried({ filters: { stage: ['pitch', 'ready'] } }));
                const dialog = await open();
                dialog.getByRole('heading', { name: 'Filters' });
                expect(said(dialog.getByRole('combobox', { name: 'Stage' }))).toContain('2 selected');
                await scene.audit();
                await click(dialog.getByRole('button', { name: 'Reset' }));
                expect(visits).toHaveLength(1);
                expect(filtered()).toEqual({});
            });

            it('run one query for three changes once Apply, which counts them, is pressed', async () => {
                await show({ filters: [flag('mine', 'Mine'), flag('long', 'Long reads'), flag('old', 'Old')] });
                const dialog = await open();
                for (const label of ['Mine', 'Long reads', 'Old']) await click(dialog.getByLabelText(label));
                expect(visits).toEqual([]);
                const apply = dialog.getByRole('button', { name: /^Apply/ });
                expect(said(apply)).toContain('3');
                await click(apply);
                expect(visits).toHaveLength(1);
                expect(filtered()).toEqual({ 'filter[mine]': '1', 'filter[long]': '1', 'filter[old]': '1' });
            });

            it('apply beside the list as they change, unless the table defers them', async () => {
                const beside = { filters: [flag('mine', 'Mine')], filtersLayout: 'beforeContent' };
                await show(beside);
                await get('complementary', 'Filters');
                await click((await find({ label: 'Mine' }))[0]);
                expect(visits).toHaveLength(1);
                await scene.clear();
                await show({ ...beside, deferFilters: true });
                await click((await find({ label: 'Mine' }))[0]);
                expect(visits).toHaveLength(1);
                await push(/^Apply/);
                expect(visits).toHaveLength(2);
            });

            it('above the list show those always on, and the others as the user adds them', async () => {
                const filters = [{ ...flag('mine', 'Mine'), alwaysOn: true }, flag('old', 'Old')];
                await show({ filters, filtersLayout: 'aboveContent' });
                await find({ label: 'Mine' });
                expect(screen.queryByLabelText('Old')).toBeNull();
                await add('Old');
                await find({ label: 'Old' });
            });

            it('show the chips that the server names, which clear the field they name', async () => {
                const reading_time = [
                    { label: 'From 5 min', removable: true, field: 'min' },
                    { label: 'Up to 10 min' },
                ];
                const filters = [{ ...flag('reading_time', 'Reading time'), form: {} }];
                await show({ filters }, {
                    ...queried({ filters: { reading_time: { min: '5', max: '10' } } }),
                    filterIndicators: { reading_time },
                } as SceneProps);
                await find({ text: 'Up to 10 min' });
                expect(screen.queryByRole('button', { name: 'Remove Up to 10 min' })).toBeNull();
                await push('Remove From 5 min');
                expect(filtered()).toEqual({ 'filter[reading_time][max]': '10' });
            });

            it('open from their chips, and apply what the user chooses at once', async () => {
                await show({ filters: [stages, featured] }, pitched);
                await click(await get('combobox', 'Stage: Pitch'));
                await click(await get('option', 'Ready'));
                expect(visits.at(-1)?.query.getAll('filter[stage][]')).toEqual(['pitch', 'ready']);
            });

            it('are added at the end of the chips, where one opens by itself', async () => {
                await show({ filters: [stages, featured, flag('mine', 'Mine')] }, pitched);
                await add('Featured');
                await click(await get('option', 'Yes'));
                expect(query()).toMatchObject({ 'filter[featured]': '1' });
                await get('combobox', 'Featured');
                await add('Mine');
                expect(query()).toMatchObject({ 'filter[mine]': '1' });
            });

            it('give the focus to the filter that the user adds, and back to the button when they add none', async () => {
                const reading = { ...flag('reading', 'Reading time'), form: { components: [] } };
                await show({ filters: [stages, reading] }, pitched);
                const button = await get('button', 'Add filter');
                await focus(button);
                await click(button);
                const item = await get('menuitem', 'Reading time');
                await waitFor(() => expect(screen.getByRole('menu').contains(document.activeElement)).toBe(true));
                await press(item, 'Escape');
                await waitFor(() => expect(document.activeElement).toBe(button));
                await add('Reading time');
                const popover = await get('dialog', 'Reading time');
                await waitFor(() => expect(popover.contains(document.activeElement)).toBe(true));
            });

            it("send what a chip's popover still waits for as it closes", async () => {
                const from = { component: 'TextInput', name: 'min', label: 'From', required: false };
                const reading = { ...flag('reading', 'Reading time'), form: { components: [from] } };
                await show({ filters: [reading] }, queried({ filters: { reading: { min: '5' } } }));
                const chip = await get('button', 'Reading time');
                await click(chip);
                await type((await find({ label: 'From' }))[0], '7');
                await click(chip);
                await waitFor(() => expect(query()).toMatchObject({ 'filter[reading][min]': '7' }));
            });
        });

        describe('its groups', () => {
            const groups = [{ name: 'status', label: 'Status', collapsible: true }];

            it('run their rows under their own, which collapse them', async () => {
                await show({ groups }, byStatus);
                const draft = await get('button', 'Draft');
                const rows = within(await table())
                    .getAllByRole('row')
                    .map(said);
                expect(rows.slice(1)).toEqual([
                    'Published',
                    expect.stringContaining('Rust in production'),
                    'Draft',
                    expect.stringContaining('Async traits'),
                    expect.stringContaining('Zero-cost futures'),
                ]);
                expect(draft.getAttribute('aria-expanded')).toBe('true');
                await click(draft);
                expect(draft.getAttribute('aria-expanded')).toBe('false');
                expect(screen.queryByText('Async traits')).toBeNull();
                await row('Rust in production');
                await scene.audit();
            });

            it('start folded where the table asks for it, until their row opens them', async () => {
                await show({ groups: [{ ...groups[0], collapsed: true }] }, byStatus);
                const draft = await get('button', 'Draft');
                expect(draft.getAttribute('aria-expanded')).toBe('false');
                await click(draft);
                await row('Async traits');
                expect(screen.queryByText('Rust in production')).toBeNull();
            });

            it('turn off in the Display panel, a default group too', async () => {
                const defaultGroup = { column: 'status', descending: false };
                await show({ groups, defaultGroup }, byStatus);
                await push('Display');
                await click(await get('combobox', 'Group by'));
                await click(await get('option', 'Not grouped'));
                expect(query().group).toBe('');
            });

            const summed = (name: string, label: string) => column(name, label, { summarizers: [{ kind: 'count' }] });
            const inDraft = (summaries: SceneProps['pageSummaries']): SceneProps => ({
                ...byStatus,
                groups: [{ key: 'draft', title: 'Draft', start: 0, count: 2, summaries: summaries ?? undefined }],
            });
            const heading = async () => within((await get('button', 'Draft')).closest('tr')!);

            it('sum up in their heading when one column does, and in a row of their own when more do', async () => {
                await show({ groups, columns: [summed('title', 'Title')] }, inDraft({ title: { count: 2 } }));
                expect((await (await heading()).findAllByRole('definition')).map(said)).toEqual(['2']);
                expect(screen.queryByRole('rowheader', { name: 'Draft' })).toBeNull();
                await scene.clear();
                const columns = [column('id', 'ID'), summed('title', 'Title'), summed('status', 'Status')];
                await show({ groups, columns }, inDraft({ title: { count: 2 }, status: { count: 2 } }));
                await get('rowheader', 'Draft');
                expect((await heading()).queryByRole('definition')).toBeNull();
                await scene.audit();
            });

            it('show every sum in their heading while they are folded', async () => {
                const columns = [column('id', 'ID'), summed('title', 'Title'), summed('status', 'Status')];
                const folded = [{ ...groups[0], collapsed: true }];
                await show({ groups: folded, columns }, inDraft({ title: { count: 2 }, status: { count: 3 } }));
                const draft = await heading();
                expect((await draft.findAllByRole('term')).map(said)).toEqual(['Title (Count)', 'Status (Count)']);
                expect(draft.getAllByRole('definition').map(said)).toEqual(['2', '3']);
                expect(screen.queryByRole('rowheader', { name: 'Draft' })).toBeNull();
            });
        });

        describe('its Display panel', () => {
            it('holds the sort, the group and the columns', async () => {
                const toggled = [{ ...sortable[0], toggleable: true }, sortable[1]];
                await show({ columns: toggled, groups: [{ name: 'status', label: 'Status' }] });
                expect(screen.queryByRole('combobox', { name: 'Sort by' })).toBeNull();
                await push('Display');
                const panel = within(await get('dialog', 'Display'));
                await panel.findByRole('combobox', { name: 'Sort by' });
                panel.getByRole('combobox', { name: 'Group by' });
                panel.getByRole('list', { name: 'Columns' });
                await scene.audit();
            });

            it('leaves the sort alone to the headings that give every order, but beside other controls or over cards', async () => {
                const display = () => screen.queryByRole('button', { name: 'Display' });
                await show({ columns: sortable, searchable: false });
                await row('Rust in production');
                expect(display()).toBeNull();
                await scene.clear();
                await show({ columns: sortable, searchable: true });
                await get('button', 'Display');
                await scene.clear();
                onPhone();
                await show({ columns: sortable, searchable: false });
                await get('button', 'Display');
            });

            it('offers the default order that no heading gives back', async () => {
                const defaultSort = { column: 'created_at', descending: true };
                await show(
                    { columns: sortable, searchable: false, defaultSort },
                    queried({ sort: [{ name: 'title', descending: false }] }),
                );
                await push('Display');
                await click(await get('combobox', 'Sort by'));
                await click(await get('option', 'Default order'));
                expect(query()).not.toHaveProperty('sort');
            });

            it('shows the sort that the list has, the default order included', async () => {
                const levels = [
                    { name: 'status', descending: false },
                    { name: 'title', descending: true },
                ];
                const defaults = {
                    columns: sortable,
                    defaultSort: { column: 'status', descending: false },
                    defaultSortThen: [{ column: 'title', descending: true }],
                };
                const sortedBy = async (sort: TableQuery['sort']) => {
                    await show(defaults, queried({ sort }));
                    await push('Display');
                    return get('combobox', 'Sort by');
                };
                expect(said(await sortedBy(levels))).toBe('Default (Status, then Title)');
                await scene.clear();
                expect(said(await sortedBy([levels[1]]))).toBe('Title, descending');
                await scene.clear();
                const select = await sortedBy([levels[1], { name: 'status', descending: true }]);
                expect(said(select)).toBe('Title, descending, then Status, descending');
                await click(select);
                await click(await get('option', 'Default (Status, then Title)'));
                expect(query()).not.toHaveProperty('sort');
            });

            it('switches to the board from the toolbar, which offers no layout that the table lacks', async () => {
                await show({ board: { column: 'status' } });
                const layouts = within(await get('group', 'Layout'));
                expect(layouts.queryByRole('button', { name: 'Calendar' })).toBeNull();
                await click(layouts.getByRole('button', { name: 'Board' }));
                expect(query().layout).toBe('board');
            });

            it("lays the columns out as the user's default view does", async () => {
                const layout = {
                    columnVisibility: { status: false },
                    columnOrder: [],
                    pinned: [],
                    columnSizing: {},
                    density: 'compact',
                };
                const view = { id: '1', name: 'Titles', state: { query: '', layout }, shared: false };
                const savedViews = { views: [{ ...view, isDefault: true, isOwn: true }], canShare: false };
                await show({ columns: [title, { ...status, toggleable: true }] }, { savedViews } as SceneProps);
                await row('Rust in production');
                await waitFor(async () => expect(await labels()).not.toContain('Status'));
            });
        });

        describe('its columns in the Display panel', () => {
            const toggled = [column('id', 'ID'), title, column('status', 'Status')].map((shown) => ({
                ...shown,
                toggleable: true,
            }));
            const display = async (columns: object[]) => {
                await show({ columns });
                await push('Display');
                return within(await get('list', 'Columns'));
            };
            const order = (list: Pick<typeof screen, 'getAllByRole'>) =>
                list.getAllByRole<HTMLButtonElement>('checkbox').map(({ labels }) => said(labels[0]));
            const options = async (name: string) => {
                await push(`Options of ${name}`);
                return within(await get('dialog', name));
            };

            it('start with the title that the table keeps first, which nothing moves', async () => {
                const list = await display(toggled);
                expect((await labels()).filter(Boolean)).toEqual(['Title', 'ID', 'Status']);
                expect(order(list)).toEqual(['Title', 'ID', 'Status']);
                const pin = list.getByRole('button', { name: 'Pin Title' });
                expect([pin.getAttribute('aria-pressed'), pin.getAttribute('aria-disabled')]).toEqual(['true', 'true']);
                expect(list.queryByRole('button', { name: 'Reorder Title' })).toBeNull();
                const moves = await options('Title');
                for (const name of ['Move Title up', 'Move Title down']) {
                    expect(moves.getByRole('button', { name }).getAttribute('aria-disabled')).toBe('true');
                }
            });

            it('move by one place among the others', async () => {
                const list = await display(toggled);
                await tabTo(list.getByRole('button', { name: 'Options of Status' }));
                expect(said(await get('tooltip'))).toBe('Options of Status');
                const status = await options('Status');
                await click(status.getByRole('button', { name: 'Move Status up' }));
                expect(order(list)).toEqual(['Title', 'Status', 'ID']);
                expect((await labels()).filter(Boolean)).toEqual(['Title', 'Status', 'ID']);
                await click(status.getByRole('button', { name: 'Move Status down' }));
                expect(order(list)).toEqual(['Title', 'ID', 'Status']);
            });

            it("keep the table's own order on a phone, which keeps no title in view", async () => {
                onPhone();
                withoutAnimations();
                const list = await display(toggled);
                expect(order(list)).toEqual(['ID', 'Title', 'Status']);
                expect(list.getByRole('button', { name: 'Pin Title' }).getAttribute('aria-pressed')).toBe('false');
            });

            it('lay the table out at once, and come back on Reset layout', async () => {
                const list = await display(toggled);
                expect(screen.queryByRole('button', { name: 'Reset layout' })).toBeNull();
                await click(list.getByRole('checkbox', { name: 'Status' }));
                expect(await labels()).not.toContain('Status');
                const id = await options('ID');
                const width = id.getByRole('spinbutton', { name: 'Width of ID' });
                await type(width, '240');
                await blur(width);
                expect((await get('columnheader', 'ID')).style.width).toBe('240px');
                await click(screen.getByRole('button', { name: 'Reset layout', hidden: true }));
                expect(await labels()).toContain('Status');
                expect((await get('columnheader', 'ID')).style.width).not.toBe('240px');
            });

            it('are searched from ten on, and the found ones stay in their order', async () => {
                await display(toggled);
                expect(screen.queryByRole('textbox', { name: 'Search columns' })).toBeNull();
                await scene.clear();
                const many = Array.from({ length: 10 }, (_, index) => ({
                    ...column(`column_${index}`, `Column ${index}`),
                    toggleable: true,
                }));
                const list = await display(many);
                const search = await get('textbox', 'Search columns');
                await type(search, 'column 7');
                expect(order(list)).toEqual(['Column 7']);
                expect(list.queryByRole('button', { name: 'Reorder Column 7' })).toBeNull();
                await type(search, 'nothing');
                await find({ text: 'No column matches' });
            });
        });

        describe('its saved views', () => {
            const view = (id: string, name: string, query: string, more: Partial<SavedView> = {}): SavedView => ({
                id,
                name,
                state: { query, layout: null },
                shared: false,
                isDefault: false,
                isOwn: true,
                ...more,
            });
            const drafts = view('1', 'Drafts', 'search=draft', { isDefault: true });
            const theirs = view('2', "This week's tutorials", 'sort=-title', { isOwn: false, shared: true });
            const open = async (views: SavedView[], url = '/admin/posts', shown: object = {}) => {
                const savedViews: SavedViews = { views, canShare: true };
                await show(shown, { savedViews, page: { url } } as SceneProps);
                await push(/^Views/);
            };
            const offers = (name: string) => screen.queryByRole('menuitem', { name }) !== null;

            it('say that there is none', async () => {
                await open([]);
                await find({ text: 'No saved views yet' });
            });

            it("open the list with the view's query and layout", async () => {
                const layout = {
                    columnVisibility: { status: false },
                    columnOrder: [],
                    pinned: [],
                    columnSizing: {},
                    density: 'comfortable' as const,
                };
                const spam = { ...drafts, state: { query: 'tab=spam', layout } };
                await open([spam], undefined, { columns: [title, { ...status, toggleable: true }] });
                await click(await get('menuitemradio', /^Drafts/));
                expect(visits.at(-1)?.path).toBe('/admin/posts');
                expect(query()).toEqual({ tab: 'spam' });
                await waitFor(async () => expect(await labels()).not.toContain('Status'));
            });

            it('name the one that shows, whose owner changes it and whose others copy it', async () => {
                await open([drafts, theirs], '/admin/posts?search=draft');
                await get('menuitem', 'Rename…');
                screen.getByRole('button', { name: 'Views: Drafts', hidden: true });
                expect(['Remove default', 'Share with the team', 'Save a copy…'].map(offers)).toEqual([
                    true,
                    true,
                    false,
                ]);
                await scene.audit();
                await scene.clear();
                await open([drafts, theirs], '/admin/posts?sort=-title');
                await get('menuitem', 'Save a copy…');
                expect(['Rename…', 'Delete…'].map(offers)).toEqual([false, false]);
            });

            it('mark one that the list has changed since, which its name opens again', async () => {
                const layout = {
                    columnVisibility: { status: false },
                    columnOrder: [],
                    pinned: [],
                    columnSizing: {},
                    density: 'comfortable' as const,
                };
                const changed = { ...drafts, isDefault: false, state: { query: 'search=draft', layout } };
                const toggleable = [title, { ...status, toggleable: true }];
                await open([changed], '/admin/posts?search=draft', { columns: toggleable });
                const again = await get('menuitemradio', /^Drafts/);
                screen.getByRole('button', { name: 'Views: Drafts, Edited', hidden: true });
                expect(again.getAttribute('aria-checked')).toBe('false');
                await click(again);
                await get('button', 'Views: Drafts');
            });

            it("save the list's query, without its page, and layout, and reload themselves alone", async () => {
                await open([drafts], '/admin/posts?search=rust&page=3');
                await click(await get('menuitem', 'Save view…'));
                await type(await get('textbox', 'Name'), 'Rust');
                await click(await get('checkbox', 'Share with the team'));
                await push('Save');
                const { method, path, data, options } = visits.at(-1)!;
                expect([method, path]).toEqual(['post', '/admin/posts/saved-views']);
                expect(data).toMatchObject({ name: 'Rust', isDefault: false, shared: true, query: 'search=rust' });
                expect(data).toHaveProperty('layout.columnVisibility');
                expect(options.only).toEqual(['savedViews']);
            });
        });

        describe('its live updates', () => {
            const broadcasts = { page: { panel: { broadcasting: { key: 'forge' } } } } as unknown as SceneProps;
            const reloads = () => visits.map(({ options }) => options);
            // Whether Inertia goes on to reload the page's live props, which listen on the event's channel.
            const hear = async (event: string, props: string[], payload: object = {}) => {
                const channel = { name: 'posts.forge', type: 'private' };
                const detail = { props, channel, event, payload };
                const goesOn = document.dispatchEvent(new CustomEvent('inertia:live', { cancelable: true, detail }));
                await settle();
                return goesOn;
            };
            // The first event that the list hears, whose code may still load.
            const listens = (...event: Parameters<typeof hear>) =>
                waitFor(async () => expect(await hear(...event)).toBe(false));
            const write = (...keys: number[]) => ({
                panel: '/admin',
                tenant: null,
                resource: 'posts',
                keys,
                actor: 2,
                deleted: false,
            });

            it("count the host's events and the records that a write changed, until the user asks for them", async () => {
                await show({ live: { auto: false } }, broadcasts);
                await listens('CommentPosted', ['tabCounts', 'records'], { comment: 7 });
                expect(await hear('CommentPosted', ['tabCounts', 'records'], { comment: 8 })).toBe(false);
                await get('button', '2 updated · Refresh');
                expect(await hear(RECORDS_CHANGED, ['records'], write(3, 4))).toBe(false);
                expect(await hear(RECORDS_CHANGED, ['records'], write(4))).toBe(false);
                await get('button', '4 updated · Refresh');
                expect(await hear('UserInvited', ['navigationBadges']), 'none of the list').toBe(true);
                await get('button', '4 updated · Refresh');
                expect(visits).toEqual([]);
            });

            it('come on their own at most once every two seconds, with the other props that the event feeds', async () => {
                await show({ live: { auto: true }, infiniteScroll: true }, broadcasts);
                await listens('CommentPosted', ['tabCounts'], { comment: 7 });
                await waitFor(() => expect(visits).toHaveLength(1));
                expect(reloads()[0].only).toContain('records');
                expect(screen.queryByRole('button', { name: /updated/ })).toBeNull();
                await hear(RECORDS_CHANGED, ['records'], write(2));
                await hear(RECORDS_CHANGED, ['records', 'navigationBadges'], write(3));
                expect(visits).toHaveLength(1);
                await waitFor(() => expect(visits).toHaveLength(2), { timeout: 4000 });
                expect(reloads()[1].only).toEqual(expect.arrayContaining(['records', 'navigationBadges']));
            });
        });

        describe('on a calendar', () => {
            const meetups = [
                { id: 1, title: 'Async Rust', starts_at: '2026-12-30T18:00:00Z', ends_at: '2026-12-30T21:00:00Z' },
                { id: 2, title: 'WebAssembly', starts_at: '2026-12-30T22:00:00Z', ends_at: '2026-12-31T01:00:00Z' },
            ];
            const calendar = async (
                view: 'month' | 'agenda' | undefined,
                width: number,
                rows: ResourceRecord[] = meetups,
            ) => {
                vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(width);
                // The address has the view that the user chose, and none where the list opens on its default.
                const url = `/admin/posts${view ? `?calendar=${view}` : ''}`;
                const query = { layout: 'calendar', calendar: view ?? 'month', date: '2026-12-01' } as const;
                const shown = { calendar: { start: 'starts_at', end: 'ends_at' }, toolbarActions: [remove] };
                await show(shown, { rows, ...queried(query), page: { url } });
            };

            it("shows an event's hour where the month has the room", async () => {
                await calendar('month', 1100);
                await find({ text: '6:00pm' });
                await scene.audit();
            });

            it('shows the start alone of a record without an end, in its own direction as its title is', async () => {
                await calendar('agenda', 1100, [{ ...meetups[0], ends_at: null }]);
                for (const text of ['6:00pm', 'Async Rust']) {
                    await find({ text });
                    expect(screen.getByText(text).tagName).toBe('BDI');
                }
            });

            it('draws a record in the color that the calendar gives it, and marks it in the agenda', async () => {
                const [workshop, talk] = meetups;
                const colored: ResourceRecord[] = [{ ...workshop, $layoutColor: 'warning' }, talk];
                const colorOf = (title: string) => {
                    const event = screen.getAllByText(title)[0].closest('[data-event]')!;
                    return ['warning', 'primary'].filter(
                        (color) => event.matches(`.color-${color}`) || event.querySelector(`.color-${color}`),
                    );
                };
                await calendar('month', 1100, colored);
                await find({ text: 'Async Rust' });
                expect([colorOf('Async Rust'), colorOf('WebAssembly')]).toEqual([['warning'], ['primary']]);
                await scene.clear();
                await calendar('agenda', 1100, colored);
                await find({ text: 'Async Rust' });
                expect([colorOf('Async Rust'), colorOf('WebAssembly')]).toEqual([['warning'], ['primary']]);
                await scene.clear();
                await calendar('month', 366, colored);
                await get('link', 'Show December 30, 2026: Async Rust, WebAssembly');
                const dots = [...document.querySelectorAll('[data-dot]')].slice(0, 2);
                expect(dots.map((dot) => dot.matches('.color-warning'))).toEqual([true, false]);
            });

            it("names a narrow month's days by their events, and opens one in the agenda", async () => {
                await calendar('month', 366);
                const day = await get('link', 'Show December 30, 2026: Async Rust, WebAssembly');
                await get('link', 'Show December 31, 2026: WebAssembly');
                expect(screen.queryByText('Async Rust')).toBeNull();
                await scene.audit();
                await click(day);
                expect(query()).toMatchObject({ calendar: 'agenda', date: '2026-12-30' });
            });

            it('heads each day of the agenda, which a month without room opens on, and selects no event', async () => {
                for (const [view, width] of [
                    ['agenda', 1100],
                    [undefined, 366],
                ] as const) {
                    await calendar(view, width);
                    await find({ text: 'Async Rust' });
                    for (const text of ['Wednesday', 'Dec 2026', '30']) await find({ text });
                    expect(screen.queryByText('Select page')).toBeNull();
                    await scene.clear();
                }
            });
        });

        describe('on a planner', () => {
            const visit = { id: 1, title: 'Checkup', starts_at: '2026-12-30T09:00:00Z', room_id: 3 };
            const rooms = [
                { value: null },
                { value: '3', label: 'Room A' },
                {
                    value: '4',
                    label: 'Room B',
                    unavailable: [{ start: '2026-12-30T00:00:00Z', end: '2026-12-31T00:00:00Z' }],
                },
            ];
            const planner = async (view: 'day' | 'week', changes: SceneProps & { rows?: ResourceRecord[] } = {}) => {
                const query = { layout: 'planner', planner: view, date: '2026-12-30' } as const;
                const shown = { planner: { start: 'starts_at', row: 'room_id' }, toolbarActions: [remove] };
                const url = `/admin/posts?layout=planner&planner=${view}`;
                await show(shown, { rows: [visit], plannerRows: rooms, ...queried(query), page: { url }, ...changes });
            };

            it('names each row, the records in it and the time that it is not free', async () => {
                await planner('week');
                const checkup = await get('link', /^Checkup, .*Room A, Wednesday, December 30, 2026$/);
                expect(link(checkup)).toMatch(/^\/admin\/posts\/1/);
                for (const text of ['None', 'Room A', 'Room B', 'Not free: Wednesday, December 30, 2026'])
                    await find({ text });
                expect(screen.queryByText('Select page'), 'a record takes no selection').toBeNull();
                expect(screen.queryByRole('navigation', { name: 'Pagination' })).toBeNull();
                await scene.audit();
            });

            it('draws a record in the color that the planner gives it', async () => {
                const checkup: ResourceRecord = { ...visit, $layoutColor: 'warning' };
                await planner('week', { rows: [checkup, { ...visit, id: 2, title: 'Surgery' }] });
                for (const [title, color] of [
                    ['Checkup', 'warning'],
                    ['Surgery', 'primary'],
                ] as const)
                    expect((await get('link', new RegExp(`^${title}, `))).className).toContain(`color-${color}`);
            });

            it('goes to the period beside it, to another view and to today', async () => {
                await planner('week');
                await get('group', 'Dec 27, 2026 – Jan 2, 2027');
                await click(await get('button', 'Next'));
                expect(query()).toMatchObject({ layout: 'planner', planner: 'week', date: '2027-01-06' });
                const views = within(await get('group', 'View'));
                expect(views.getAllByRole('button').map(said)).toEqual(['Day', 'Week', 'Month']);
                await click(views.getByRole('button', { name: 'Month' }));
                expect(query()).toMatchObject({ planner: 'month' });
                await click(await get('button', 'Today'));
                expect(query()).not.toHaveProperty('date');
            });

            it('shows its rows without a record, and says so without a row', async () => {
                await planner('day', { rows: [] });
                await find({ text: 'Room A' });
                expect(screen.queryByText('Nothing here')).toBeNull();
                await scene.clear();
                await planner('day', { rows: [], plannerRows: [] });
                await find({ text: 'Nothing here' });
                await scene.audit();
            });
        });

        describe('its pages', () => {
            it('lead to the first and the last, and to a typed one when the links leave pages out', async () => {
                const numbered = (number: number | null) => ({
                    url: null,
                    label: number ? String(number) : '...',
                    page: number,
                    active: number === 3,
                });
                const links = [null, 1, 2, 3, 4, null, 9, null].map(numbered);
                const third = page({ current_page: 3, last_page: 9, total: 90, links } as Partial<Paginator>);
                await show({ extremePaginationLinks: true }, { paginator: third });
                const pager = within(await get('navigation', 'Pagination'));
                await click(pager.getByRole('button', { name: 'Last' }));
                expect(query().page).toBe('9');
                await click(pager.getByRole('button', { name: 'First' }));
                expect(query().page).toBe('1');
                const jump = pager.getByRole('spinbutton');
                const count = visits.length;
                await type(jump, '12');
                await press(jump, 'Enter');
                expect(visits, 'the list has no such page').toHaveLength(count);
                await type(jump, '6');
                await press(jump, 'Enter');
                expect(query().page).toBe('6');
                await scene.audit();
            });

            it('show no pager on the only page, which counts its records, nor on an empty one', async () => {
                await show();
                await find({ text: '3 posts' });
                expect(screen.queryByRole('navigation', { name: 'Pagination' })).toBeNull();
                await scene.clear();
                await show({ withoutPagination: true, paginationPageOptions: [1000] });
                await find({ text: '3 posts' });
                expect(screen.queryByRole('navigation', { name: 'Pagination' })).toBeNull();
                await scene.clear();
                await show({}, { rows: [] });
                expect(screen.queryByRole('navigation', { name: 'Pagination' })).toBeNull();
            });

            it('mark the one that shows, and no other', async () => {
                const link = (page: number | null) => ({ url: null, label: String(page), page, active: page === 2 });
                const links = [null, 1, 2, 3, null].map(link);
                const second = page({ current_page: 2, last_page: 3, total: 30, links } as Partial<Paginator>);
                await show({ extremePaginationLinks: true }, { paginator: second });
                const buttons = within(await get('navigation', 'Pagination')).getAllByRole('button');
                expect(buttons.filter((button) => button.hasAttribute('aria-current')).map(said)).toEqual(['2']);
            });

            it('offer a page size only while the smallest leaves records out', async () => {
                const sizes = { paginationPageOptions: [10, 25] };
                await show(sizes);
                await find({ text: '3 posts' });
                expect(screen.queryByRole('combobox', { name: 'Rows per page' })).toBeNull();
                await scene.clear();
                await show(sizes, { paginator: page({ last_page: 3, total: 30 }) });
                await get('combobox', 'Rows per page');
            });

            it('open on the tab that the query names', async () => {
                const tabs = [
                    { name: 'all', label: 'All' },
                    { name: 'drafts', label: 'Drafts' },
                ];
                await show({ tabs }, queried({ tab: 'drafts' }));
                expect((await get('tab', 'Drafts')).getAttribute('aria-selected')).toBe('true');
                expect((await get('tabpanel', 'Drafts')).contains(await table())).toBe(true);
                await click(await get('tab', 'All'));
                expect(query()).toMatchObject({ tab: 'all' });
            });

            it('count the records of a tab beside its label, up to the limit that the list counts to', async () => {
                const tabs = [
                    { name: 'all', label: 'All' },
                    { name: 'drafts', label: 'Drafts', badgeCount: true },
                ];
                for (const [drafts, name] of [
                    [4, 'Drafts 4'],
                    [10_001, 'Drafts 10000+'],
                ] as const) {
                    await show({ tabs, countLimit: 10_000 }, { tabCounts: { drafts } } as SceneProps);
                    await waitFor(async () =>
                        expect(said(await get('tab', /^Drafts/))?.replace(/^Drafts ?/, 'Drafts ')).toBe(name),
                    );
                    await scene.audit();
                    await scene.clear();
                }
            });

            it('mark the open tab, and colour a count by its badge unless it counts none', async () => {
                const tabs = [
                    { name: 'all', label: 'All' },
                    { name: 'drafts', label: 'Drafts', badgeCount: true, badgeColor: 'warning' },
                    { name: 'review', label: 'In review', badgeCount: true },
                    { name: 'spam', label: 'Spam', badgeCount: true, badgeColor: 'danger' },
                ];
                await show({ tabs }, { tabCounts: { drafts: 4, review: 2, spam: 0 } } as SceneProps);
                const list = within(await get('tablist', 'Posts tabs'));
                const states = () => list.getAllByRole('tab').map((tab) => tab.dataset.halogenState);
                expect(states()).toEqual(['active', 'inactive', 'inactive', 'inactive']);
                const color = async (count: string) =>
                    (await list.findByText(count)).closest<HTMLElement>('[data-halogen-badge]')!.dataset.halogenColor;
                expect([await color('4'), await color('2'), await color('0')]).toEqual(['warning', 'gray', 'gray']);
            });

            it('stop polling while the viewer pauses it, which the browser keeps', async () => {
                const polled = { pollingInterval: 30_000, pollingToggle: true };
                await show(polled);
                await push('Pause live updates');
                await get('button', 'Resume live updates');
                await scene.clear();
                await show(polled);
                await push('Resume live updates');
                await get('button', 'Pause live updates');
            });
        });

        describe('its selection', () => {
            const actions = { toolbarActions: [remove] };

            it('marks the page’s checkbox mixed while some of its rows are selected', async () => {
                await show(actions);
                const whole = await get('checkbox', 'Select page');
                await select('Rust in production');
                expect(whole.getAttribute('aria-checked')).toBe('mixed');
                expect((await row('Rust in production')).getAttribute('aria-selected')).toBe('true');
                expect((await row('Async traits')).getAttribute('aria-selected')).toBe('false');
                await select('Async traits');
                await select('Zero-cost futures');
                expect(whole.getAttribute('aria-checked')).toBe('true');
            });

            it('leaves out a record that its own action deletes, once it is gone', async () => {
                const recordActions = { '1': { delete: {} }, '2': { delete: {} }, '3': { delete: {} } };
                await show({ ...actions, recordActions: [remove] }, { page: { recordActions } });
                await select('Rust in production');
                await select('Async traits');
                await push('Open actions for Async traits');
                await click(await get('menuitem', 'Delete'));
                const count = async () => said(await bar());
                expect(visits.at(-1)?.path).toBe('/admin/posts/2/actions/delete');
                expect(await count()).toContain('2 selected');
                await visits.at(-1)!.options.onSuccess?.({ props: {} } as never);
                await waitFor(async () => expect(await count()).toContain('1 selected'));
                expect(selected()).toEqual(['Select Rust in production']);
            });

            it('takes the rows between the last one clicked and a shift-clicked one', async () => {
                await show(actions);
                const boxes = async () => within(await table()).getAllByRole('checkbox', { name: /^Select (?!page)/ });
                await click((await boxes())[0]);
                await click((await boxes())[2], { shiftKey: true });
                expect(selected()).toHaveLength(3);
                await click((await boxes())[1]);
                await click((await boxes())[0], { shiftKey: true });
                expect(selected()).toEqual(['Select Zero-cost futures']);
            });

            it('shows its bar beside the search and the column names, whose sorts the focus skips meanwhile', async () => {
                const [byTitle, byStatus] = sortable;
                const columns = [byTitle, { ...byStatus, searchableIndividually: true }];
                await show({ ...actions, searchable: true, columns });
                const input = await search();
                const sort = await get('button', 'Title');
                expect(sort.tabIndex).toBe(0);
                expect(screen.queryByRole('button', { name: 'Delete' })).toBeNull();
                await select('Rust in production');
                within(await bar()).getByRole('button', { name: 'Delete' });
                expect((await table()).contains(await bar()), 'it is none of the rows and cells').toBe(false);
                expect([await search(), sort.tabIndex]).toEqual([input, -1]);
                await get('textbox', 'Search by Status');
                expect(await labels()).toContain('Title');
                await scene.audit();
                await click(within(await bar()).getByRole('button', { name: 'Clear selection' }));
                expect(screen.queryByRole('region', { name: 'Selected posts' })).toBeNull();
                expect(document.activeElement).toBe(await get('checkbox', 'Select page'));
            });

            it('clears with Escape from a row, whose focus stays, and leaves a field its own', async () => {
                await show({ ...actions, searchable: true });
                const checkbox = within(await row('Rust in production')).getByRole('checkbox');
                await focus(checkbox);
                await click(checkbox);
                await bar();
                await press(await search(), 'Escape');
                await bar();
                await press(checkbox, 'Escape');
                expect(screen.queryByRole('region', { name: 'Selected posts' })).toBeNull();
                expect(document.activeElement).toBe(checkbox);
            });

            it('is offered to the assistant while a list open to it has records selected', async () => {
                const table = { ...posts.table, ...actions };
                const offered = () => contextOffers().filter(({ type }) => type === 'selection');
                const open = { ...posts, table, openToAi: true } as unknown as Resource;
                await scene.show({ resourcePage: 'index', resource: open, records, headerActions: [], props: {} });
                expect(offered()).toEqual([]);
                await select('Rust in production');
                await waitFor(() => expect(offered().map(({ label }) => label)).toEqual(['Selected posts']));
                await select('Async traits');
                expect(offered()[0].read()).toEqual({
                    type: 'selection',
                    resource: 'posts',
                    selection: { keys: ['1', '2'] },
                    query: '',
                });
                await push('Clear selection');
                await waitFor(() => expect(offered()).toEqual([]));
                await scene.clear();

                await show(actions);
                await select('Rust in production');
                await bar();
                expect(contextOffers(), 'the resource is not open to it').toEqual([]);
                await scene.clear();

                const headerActions = [{ type: 'action', name: 'attach', label: 'Add existing', isBuiltin: true }];
                const managed = { ...open, table: { ...table, headerActions } } as unknown as Resource;
                await scene.show({ resource: managed, records, props: {} });
                await select('Rust in production');
                await bar();
                expect(contextOffers(), 'another page embeds the table').toEqual([]);
            });

            it("offers the board's cards from its bar, and clears with Escape from a card", async () => {
                const boardColumns = [
                    { value: 'draft', label: 'Draft', total: 2 },
                    { value: 'published', label: 'Published', total: 1 },
                ];
                const props = { ...queried({ layout: 'board' }), boardColumns };
                await show({ ...actions, board: { column: 'status' } }, props);
                await get('heading', /Draft/);
                const card = await get('checkbox', 'Select Async traits');
                await click(card);
                expect(screen.queryByRole('checkbox', { name: 'Select page' })).toBeNull();
                await click(within(await bar()).getByRole('button', { name: 'Select the 3 shown' }));
                expect(selected()).toHaveLength(3);
                await press(card, 'Escape');
                expect(screen.queryByRole('region', { name: 'Selected posts' })).toBeNull();
            });

            it('offers the restore and the permanent delete only while a record of the page allows them', async () => {
                const names = ['Delete', 'Restore', 'Delete permanently'];
                const toolbarActions = ['delete', 'restore', 'force-delete'].map((name, index) => ({
                    ...remove,
                    name,
                    label: names[index],
                }));
                const offered = async (second: string[]) => {
                    const bulkActions = { '1': ['delete'], '2': second, '3': ['delete'] };
                    await show({ toolbarActions }, { page: { bulkActions } });
                    await select('Rust in production');
                    const shown = within(await bar());
                    const found = names.filter((name) => shown.queryByRole('button', { name, hidden: true }));
                    await scene.clear();
                    return found;
                };
                expect(await offered(['delete'])).toEqual(['Delete']);
                expect(await offered(['restore', 'force-delete'])).toEqual(names);
            });

            it('offers as many records as a queued action takes, past which the others say why they wait', async () => {
                const archive = { name: 'archive', label: 'Archive', requiresConfirmation: false, queued: true };
                const names = ['delete', 'archive'];
                await show(
                    { toolbarActions: [remove, archive], maxSelectableRecords: 1000 },
                    {
                        paginator: page({ total: 1204, last_page: 121 }),
                        page: { bulkActions: { '1': names, '2': names, '3': names } },
                    },
                );
                await click(await get('checkbox', 'Select page'));
                await push('Select all 1204');
                const button = async (name: string) => within(await bar()).getByRole('button', { name });
                const late = await button('Delete');
                expect(late.getAttribute('aria-disabled')).toBe('true');
                expect(described(late)).toContain('At most 1000 records at a time');
                expect((await button('Archive')).getAttribute('aria-disabled')).not.toBe('true');
                await scene.audit();
            });

            it('asks to type the count before a permanent delete of every matching record, and of no fewer', async () => {
                const destroy = { ...remove, requiresConfirmation: true, color: 'danger' };
                await show(
                    { toolbarActions: [destroy], maxSelectableRecords: 5000 },
                    { paginator: page({ total: 1204, last_page: 121 }) },
                );
                const confirm = async () => {
                    await click(within(await bar()).getByRole('button', { name: 'Delete' }));
                    return within(await get('alertdialog'));
                };
                await click(await get('checkbox', 'Select page'));
                const few = await confirm();
                expect(few.queryByRole('textbox')).toBeNull();
                expect(few.getByRole<HTMLButtonElement>('button', { name: 'Delete 3 posts' }).disabled).toBe(false);
                await click(few.getByRole('button', { name: 'Cancel' }));
                await waitFor(() => expect(screen.queryByRole('alertdialog')).toBeNull());
                await push('Select all 1204');
                const all = await confirm();
                const input = all.getByRole('textbox', { name: 'Type 1,204 to confirm' });
                const submit = all.getByRole<HTMLButtonElement>('button', { name: 'Delete 1204 posts' });
                expect(submit.disabled).toBe(true);
                await scene.audit();
                await type(input, '1,204');
                expect(submit.disabled).toBe(false);
                fireEvent.submit(input);
                await settle();
                expect(visits).toHaveLength(1);
            });
        });

        describe('its order', () => {
            const reorderable = { reorderable: true, withoutPagination: true, toolbarActions: [remove] };
            const start = () => get('button', 'Reorder records');

            it('moves by the handles of its rows while the user reorders them, which do nothing else', async () => {
                await show(reorderable);
                expect(screen.queryByRole('button', { name: 'Reorder Rust in production' })).toBeNull();
                await click(await start());
                const handle = await get('button', 'Reorder Rust in production');
                expect(described(handle)).toMatch(/arrow keys/i);
                expect(screen.queryAllByRole('checkbox')).toEqual([]);
                expect(within(await table()).queryByRole('link')).toBeNull();
                await scene.audit();
                await push('Finish reordering');
                expect(screen.queryByRole('button', { name: 'Reorder Rust in production' })).toBeNull();
                await get('checkbox', 'Select page');
            });

            it('moves a row by its menu alone, which stops at the ends', async () => {
                await show(reorderable);
                await click(await start());
                await choose('Rust in production', 'Move down');
                await warned('Dropped Rust in production at position 2 of 3');
                const menu = await get('button', 'Open actions for Rust in production');
                await waitFor(() => expect(document.activeElement).toBe(menu));
                await waitFor(() => expect(visits).toHaveLength(1));
                expect([visits[0].method, visits[0].path]).toEqual(['post', '/admin/posts/reorderings']);
                expect(visits[0].data).toMatchObject({ keys: ['2', '1', '3'], key: '1' });
                await push('Open actions for Async traits');
                expect((await get('menuitem', 'Move up')).getAttribute('aria-disabled')).toBe('true');
                await scene.audit();
            });

            it('moves by the keyboard, and shows at once', async () => {
                await show(reorderable);
                await click(await start());
                await focus(await get('button', 'Reorder Async traits'));
                for (const key of [' ', 'ArrowUp', ' ']) await press(document.activeElement!, key);
                await waitFor(() => expect(visits).toHaveLength(1));
                const [{ method, path, data, options }] = visits;
                expect([method, path, data]).toEqual([
                    'post',
                    '/admin/posts/reorderings',
                    { keys: ['2', '1', '3'], key: '2' },
                ]);
                const shown = options.optimistic?.({ records: { data: records } } as never) as unknown as {
                    records: { data: ResourceRecord[] };
                };
                expect(shown.records.data.map(({ id }) => id)).toEqual([2, 1, 3]);
            });

            it('waits for the list to show every record, and says so', async () => {
                await show(reorderable, queried({ search: 'rust' }));
                const button = await start();
                expect(button.getAttribute('aria-disabled')).toBe('true');
                expect(described(button)).toBe('Clear the search, filters and sort to reorder');
                await click(button);
                expect(screen.queryByRole('button', { name: 'Finish reordering' })).toBeNull();
            });

            it('moves in the default sort of a client-side table, and waits for it in any other', async () => {
                const shown = {
                    ...reorderable,
                    clientSide: true,
                    defaultSort: { column: 'position', descending: false },
                };
                await show(shown, queried({ sort: [{ name: 'position', descending: false }] }));
                await click(await start());
                await get('button', 'Reorder Rust in production');
                await scene.clear();
                await show(shown, queried({ sort: [{ name: 'title', descending: false }] }));
                expect((await start()).getAttribute('aria-disabled')).toBe('true');
            });

            it('is fixed for a user whom the policy denies it', async () => {
                await show({ withoutPagination: true });
                await table();
                expect(screen.queryByRole('button', { name: 'Reorder records' })).toBeNull();
            });
        });

        describe('as a tree', () => {
            const tree = {
                tree: { maxDepth: 2 },
                reorderable: true,
                withoutPagination: true,
                toolbarActions: [remove],
            };
            // The second under the first, and the third under a record that the list doesn't hold.
            const parents = { '2': '1', '3': null };
            const nest = (props: Parameters<typeof show>[1] = {}) => show(tree, { recordParents: parents, ...props });
            const place = (element: HTMLElement) =>
                ['aria-level', 'aria-posinset', 'aria-setsize', 'aria-expanded'].map((name) =>
                    element.getAttribute(name),
                );

            it('nests its rows, and says which has a parent that the list lacks', async () => {
                await nest({ rows: [records[1], records[0], records[2]] });
                await get('treegrid', 'Posts');
                expect(place(await row('Rust in production'))).toEqual(['1', '1', '2', 'true']);
                expect(place(await row('Async traits'))).toEqual(['2', '1', '1', null]);
                expect(place(await row('Zero-cost futures'))).toEqual(['1', '2', '2', null]);
                within(await row('Zero-cost futures')).getByText('Parent not shown');
                expect(screen.getAllByText('Parent not shown')).toHaveLength(1);
                expect(screen.getAllByRole('row').slice(1).map(said)).toEqual([
                    expect.stringContaining('Rust in production'),
                    expect.stringContaining('Async traits'),
                    expect.stringContaining('Zero-cost futures'),
                ]);
                await scene.audit();
            });

            it("shows the levels at the record's title, wherever its column stands", async () => {
                onPhone();
                await show({ ...tree, columns: [status, title] }, { recordParents: parents });
                const button = await get('button', 'Hide what is under Rust in production');
                expect(said(button.closest('th')!)).toContain('Rust in production');
            });

            it('opens and closes a branch from its button, and from its row with the arrows', async () => {
                await nest();
                await push('Hide what is under Rust in production');
                expect(screen.queryByRole('row', { name: /Async traits/ })).toBeNull();
                const news = await row('Rust in production');
                expect(news.getAttribute('aria-expanded')).toBe('false');
                focus(news);
                await press(news, 'ArrowRight');
                await row('Async traits');
                await press(news, 'ArrowLeft');
                expect(screen.queryByRole('row', { name: /Async traits/ })).toBeNull();
                expect(visits).toEqual([]);
            });

            it('lists its records flat while a search or a sort shows them in another order', async () => {
                await nest({ ...queried({ search: 'rust' }), recordParents: null });
                await table();
                expect(place(await row('Async traits'))).toEqual([null, null, null, null]);
                expect(screen.queryByRole('button', { name: /what is under/ })).toBeNull();
                expect((await get('button', 'Reorder records')).getAttribute('aria-disabled')).toBe('true');
            });

            const move = async (record: string, ...keys: string[]) => {
                const handle = await get('button', `Reorder ${record}`);
                focus(handle);
                for (const key of [' ', ...keys, ' ']) await press(document.activeElement!, key);
            };

            it('sends the one row that moves, its parent and the row after it, and shows it at once', async () => {
                await nest({ page: { recordVersions: { '2': '"v7"' } } });
                await push('Reorder records');
                expect((await row('Async traits')).getAttribute('aria-level')).toBe('2');
                await move('Async traits', 'ArrowLeft');
                await waitFor(() => expect(visits).toHaveLength(1));
                const [{ method, path, data, options }] = visits;
                expect([method, path]).toEqual(['post', '/admin/posts/reorderings']);
                expect(data).toEqual({ key: '2', parent: null, before: null, version: '"v7"' });
                const page = { records: { data: records }, recordParents: parents };
                expect(options.optimistic?.(page as never)).toMatchObject({ recordParents: { '3': null } });
            });

            it('moves a row under the one before it, and out of its parent, by its menu alone', async () => {
                await nest({ page: { recordVersions: { '2': '"v7"' } } });
                await push('Reorder records');
                await push('Open actions for Async traits');
                expect(screen.queryByRole('menuitem', { name: /^Move under/ })).toBeNull();
                await click(await get('menuitem', 'Move out of Rust in production'));
                await warned('Dropped Async traits, at the top level, position 2 of 3');
                await waitFor(() => expect(visits).toHaveLength(1));
                expect(visits[0].data).toEqual({ key: '2', parent: null, before: null, version: '"v7"' });
                await scene.clear();

                await show(tree, { recordParents: { '3': '2' } });
                await push('Reorder records');
                await push('Open actions for Async traits');
                // What is under it would go too deep.
                expect(screen.queryByRole('menuitem', { name: /^Move under/ })).toBeNull();
                await press(document.activeElement!, 'Escape');
                await scene.clear();

                await show(tree, { recordParents: {} });
                await push('Reorder records');
                await choose('Async traits', 'Move under Rust in production');
                await waitFor(() => expect(visits).toHaveLength(2));
                expect(visits[1].data).toEqual({ key: '2', parent: '1', before: null });
            });

            it('keeps a row that the user may not update under its parent', async () => {
                await nest({ page: { can: { '1': ['view', 'update'], '2': ['view'], '3': ['view'] } } });
                await push('Reorder records');
                await move('Async traits', 'ArrowLeft');
                await find({ text: "You can't move Async traits to another parent." });
                await push('Open actions for Async traits');
                await get('menuitem', 'Move up');
                expect(screen.queryByRole('menuitem', { name: /^Move (under|out)/ })).toBeNull();
                expect(visits).toEqual([]);
            });

            it('moves no row whose parent the list lacks, and says why', async () => {
                await nest();
                await push('Reorder records');
                const handle = await get('button', 'Reorder Zero-cost futures');
                expect(handle.getAttribute('aria-disabled')).toBe('true');
                expect(screen.queryByRole('button', { name: 'Open actions for Zero-cost futures' })).toBeNull();
                await click(handle);
                await find({
                    text: "The parent of Zero-cost futures isn't in this list. Change it in the record's form.",
                });
                await scene.audit();
            });
        });

        describe('on a board', () => {
            const board = [
                { value: 'published', label: 'Published', total: 1 },
                { value: 'draft', label: 'Draft', total: 2 },
            ];
            const onBoard = (page: object = {}) => {
                const author = column('author', 'Author', { card: 'meta' });
                const publish = { type: 'action', name: 'publish', label: 'Publish' };
                const shown = { board: { column: 'status' }, columns: [title, author], recordActions: [publish] };
                const rows = records.map((record) => ({ ...record, author: 'Ada Obi' }));
                const props = { ...queried({ layout: 'board' }), boardColumns: board, page };
                return show(shown, { rows, ...props } as SceneProps & { rows: ResourceRecord[] });
            };
            const menu = async () => {
                await push('Open actions for Rust in production');
                await get('menuitem', 'Publish');
            };

            it('names a card by its record, describes it by its facts, and counts the cards of its column', async () => {
                await onBoard();
                const [card] = await screen.findAllByRole(
                    'row',
                    { name: 'Rust in production', description: 'Author Ada Obi' },
                    { timeout: 5000 },
                );
                const published = await get('grid', 'Published');
                expect([published.contains(card), published.getAttribute('aria-rowcount')]).toEqual([true, '1']);
                expect((await get('grid', 'Draft')).getAttribute('aria-rowcount')).toBe('2');
                await scene.audit();
            });

            it('moves a card from its menu to another column, and says where it went when it leaves the list', async () => {
                await onBoard();
                await menu();
                await click(await get('menuitem', 'Move to'));
                const present = await get('menuitemradio', 'Published');
                expect(present.getAttribute('aria-checked')).toBe('true');
                await click(await get('menuitemradio', 'Draft'));
                await waitFor(() => expect(visits).toHaveLength(1));
                const [move] = visits;
                expect([move.method, move.path]).toEqual(['patch', '/admin/posts/1/columns/status']);
                expect(move.data).toMatchObject({ value: 'draft' });
                const flash = { toasts: [{ status: 'success', title: 'Post saved', body: 'Rust in production' }] };
                move.options.onBeforeUpdate?.({
                    props: { records: { data: [] }, boardColumns: board.map((lane) => ({ ...lane, total: 0 })) },
                    flash,
                } as never);
                expect(flash.toasts[0].body).toBe('Rust in production moved to Draft, hidden by the current filters');
            });

            it('offers no move to a user who may not change the record', async () => {
                await onBoard({ can: { '1': ['view'], '2': ['view'], '3': ['view'] } });
                await menu();
                expect(screen.queryByRole('menuitem', { name: 'Move to' })).toBeNull();
            });
        });

        describe('its summaries', () => {
            const summarizers = [{ kind: 'sum', label: 'Total fees' }, { kind: 'average' }];
            const fee = column('fee', 'Fee', { numeric: { currency: 'USD' }, summarizers });
            const all = { fee: { sum: '3750.50', average: '1875.25' } };
            const summed = (props: object, shown: object = { columns: [title, fee] }) =>
                show(shown, { ...props } as SceneProps);
            const rowOf = async (name: string) => (await get('rowheader', name)).closest('tr')!;

            it('head the page and all the records, each value under what it says', async () => {
                await summed({ pageSummaries: { fee: { sum: 1250.5, average: 1250.5 } }, allSummaries: all });
                expect(said(await rowOf('This page'))).toContain('$1,250.50');
                const every = within(await rowOf('All posts'));
                for (const text of ['Total fees', '$3,750.50', 'Average', '$1,875.25']) every.getByText(text);
                await scene.audit();
            });

            it('leave out the page of a list that has one, and say when there is none to sum', async () => {
                await summed({ allSummaries: { fee: { sum: null, average: null } } });
                expect(within(await rowOf('All posts')).getAllByText('None')).toHaveLength(2);
                expect(screen.queryByRole('rowheader', { name: 'This page' })).toBeNull();
            });

            it('stand under their columns, after the actions and the checkboxes that lead the rows', async () => {
                const led = {
                    recordActions: [edit],
                    toolbarActions: [remove],
                    recordActionsPosition: 'beforeColumns',
                    columns: [title, fee],
                };
                const spans = async () => {
                    const cells = [...(await rowOf('All posts')).children] as HTMLTableCellElement[];
                    const heading = cells.findIndex((cell) => cell.tagName === 'TH');
                    expect(cells.reduce((count, cell) => count + cell.colSpan, 0)).toBe((await headers()).length);
                    expect(cells.slice(0, heading).map(said).join('')).toBe('');
                    return [heading, said(cells[heading]), said(cells[heading + 1])];
                };
                await summed({ allSummaries: all }, led);
                expect(await spans()).toEqual([
                    (await labels()).indexOf('Title'),
                    'All posts',
                    expect.stringContaining('$3,750.50'),
                ]);
                await scene.clear();
                await summed({ allSummaries: all }, { toolbarActions: [remove], columns: [fee] });
                expect(await spans()).toEqual([1, expect.stringMatching(/^All posts.*\$3,750\.50/), undefined]);
            });

            it('of every record keep their row, busy under their labels, until they load', async () => {
                await summed({ page: { allSummaries: undefined } });
                const waiting = await rowOf('All posts');
                expect(waiting.getAttribute('aria-busy')).toBe('true');
                within(waiting).getByText('Total fees');
                expect(within(waiting).queryByText('None')).toBeNull();
                await scene.clear();
                onPhone();
                await summed({ pageSummaries: { fee: { sum: 10, average: 5 } }, page: { allSummaries: undefined } });
                expect((await get('region', 'This page')).getAttribute('aria-busy')).toBeNull();
                const every = await get('region', 'All posts');
                expect(every.getAttribute('aria-busy')).toBe('true');
                within(every).getByText('Total fees');
            });

            it('sum up the cards of a phone, each value named by its label or its column', async () => {
                onPhone();
                await summed({ allSummaries: all });
                const every = within(await get('region', 'All posts'));
                expect(every.getAllByRole('term').map(said)).toEqual(['Total fees', 'Fee (Average)']);
                every.getByText('$3,750.50');
                await scene.clear();
                await summed({}, { columns: [title] });
                await get('list', 'Posts');
                expect(screen.queryByRole('region', { name: 'All posts' }), 'no column sums up').toBeNull();
            });

            it('count the icons of a column, each named by its value', async () => {
                const live = {
                    component: 'IconColumn',
                    boolean: true,
                    labels: [
                        { value: true, label: 'Live' },
                        { value: false, label: 'Not live' },
                    ],
                    summarizers: [{ kind: 'count', icons: true }],
                };
                const icons = [
                    { value: true, count: 2 },
                    { value: false, count: 1 },
                ];
                const columns = [title, column('live', 'Published', live)];
                await summed({ allSummaries: { live: { count: 3, icons } } }, { columns });
                const every = within(await rowOf('All posts'));
                await every.findByRole('img', { name: 'Live' });
                every.getByRole('img', { name: 'Not live' });
                every.getByText('2');
                await scene.clear();
                onPhone();
                await summed({ allSummaries: { live: { count: 3, icons } } }, { columns });
                const cards = within(await get('region', 'All posts'));
                expect(cards.getAllByRole('term').map(said)).toEqual(['Published (Count)']);
                await cards.findByRole('img', { name: 'Not live' });
            });

            it('show while a column that sums up does', async () => {
                const hidden = { ...fee, toggleable: true, toggledHiddenByDefault: true };
                await summed({ allSummaries: all }, { columns: [title, hidden] });
                const rows = async () => within(await table()).getAllByRole('row').length;
                expect(await rows(), 'the header and the records').toBe(4);
                await push('Display');
                await click(await get('checkbox', 'Fee'));
                await rowOf('All posts');
                expect(await rows()).toBe(5);
            });
        });

        describe('on a phone', () => {
            const cards = async () => within(await get('list', 'Posts')).getAllByRole('listitem');

            it("opens a card's record from its blank space, and leaves its controls alone", async () => {
                onPhone();
                await show({ toolbarActions: [remove] });
                const [card] = await cards();
                const followed = vi.fn((event: Event) => event.preventDefault());
                within(card).getByRole('link', { name: 'Rust in production' }).addEventListener('click', followed);
                await click(within(card).getByRole('checkbox'));
                expect(followed).not.toHaveBeenCalled();
                await click(card);
                expect(followed).toHaveBeenCalledOnce();
                const open = vi.spyOn(window, 'open').mockReturnValue(null);
                await click(card, { ctrlKey: true });
                expect(open.mock.calls.map(([url]) => new URL(String(url)).pathname)).toEqual(['/admin/posts/1/edit']);
                expect(followed, 'Firefox opens no tab for a click of a script').toHaveBeenCalledOnce();
                await scene.audit();
            });

            it('shows a card by the places that its columns take, with its checkbox and its actions', async () => {
                onPhone();
                const columns = [{ ...title, card: 'title' }, { ...status, card: 'meta' }, column('body', 'Body')];
                const rows = records.map((record) => ({ ...record, body: 'The whole post' }));
                await show({ columns, recordActions: [edit], toolbarActions: [remove] }, { rows });
                expect(screen.queryByRole('table')).toBeNull();
                const [first, ...others] = await cards();
                expect(others).toHaveLength(2);
                const card = within(first);
                card.getByRole('link', { name: 'Rust in production' });
                expect(card.getAllByRole('term').map(said)).toEqual(['Status']);
                expect(card.getAllByRole('definition').map(said)).toEqual(['published']);
                expect(card.queryByText('The whole post')).toBeNull();
                card.getByRole('checkbox', { name: 'Select Rust in production' });
                card.getByRole('button', { name: 'Open actions for Rust in production' });
            });

            it('keeps the table of a list that asks for it', async () => {
                onPhone();
                await show({ withoutStackedOnMobile: true });
                await row('Rust in production');
                expect(screen.queryByRole('list', { name: 'Posts' })).toBeNull();
            });

            it('shows each badge of a card, the first before its facts', async () => {
                onPhone();
                const badge = (name: string, label: string) => column(name, label, { badge: true, card: 'badge' });
                const id = column('id', 'ID', { card: 'meta' });
                const columns = [title, id, badge('status', 'Status'), badge('priority', 'Priority')];
                await show({ columns }, { rows: [{ ...records[0], priority: 'urgent' }] });
                const [card] = await cards();
                within(card).getByText('published');
                within(card).getByText('urgent');
                expect(said(within(card).getAllByRole('term')[0])).toBe('Status');
            });

            it('titles a card with its only column once, an image too', async () => {
                onPhone();
                await show({ columns: [{ ...title, card: 'badge' }] });
                const [card] = await cards();
                expect(within(card).getAllByText('Rust in production')).toHaveLength(1);
                await scene.clear();
                const cover = column('cover', 'Cover', { component: 'ImageColumn', alt: 'A crab', card: 'image' });
                await show({ columns: [cover] }, { rows: [{ ...records[0], cover: '/covers/rust.png' }] });
                const [pictured] = await cards();
                const [image, ...others] = await within(pictured).findAllByRole('img', { name: 'A crab' });
                expect(others).toEqual([]);
                expect(link(image.closest('a')!)).toMatch(/^\/admin\/posts\/1/);
            });

            it('leaves out an image that fails to load, or that the record lacks', async () => {
                onPhone();
                const cover = column('cover', 'Cover', { component: 'ImageColumn', alt: 'A cover', card: 'image' });
                const rows = [{ ...records[0], cover: '/covers/rust.png' }, records[1]];
                await show({ columns: [cover, { ...title, card: 'title' }] }, { rows });
                const [pictured, bare] = await cards();
                const image = await within(pictured).findByRole('img', { name: 'A cover' });
                expect(within(bare).queryByRole('img')).toBeNull();
                fireEvent.error(image);
                await waitFor(() => expect(within(pictured).queryByRole('img')).toBeNull());
                within(pictured).getByRole('link', { name: 'Rust in production' });
            });

            it("opens a card's image beside the title, which goes on leading to the record", async () => {
                onPhone();
                const more = { component: 'ImageColumn', alt: 'Hall', openable: true, card: 'image' };
                const photo = { name: 'a.png', type: 'image/png', viewer: 'image', url: '/a.png' };
                const columns = [column('cover', 'Cover', more), { ...title, card: 'title' }];
                await show({ columns }, { rows: [{ ...records[0], cover: photo }] });
                const [card] = await cards();
                const opener = await within(card).findByRole('button', { name: 'Open Hall' });
                expect(opener.closest('a')).toBeNull();
                expect(link(within(card).getByRole('link', { name: 'Rust in production' }))).toMatch(
                    /^\/admin\/posts\/1/,
                );
                await click(opener);
                const viewer = await get('dialog', 'a.png');
                expect(card.contains(viewer), 'the card would cap the image that the user zooms').toBe(false);
            });

            it('leaves a blank value off a card, unless its column has something to show for it', async () => {
                onPhone();
                const fact = (name: string, label: string, more?: object) =>
                    column(name, label, { card: 'meta', ...more });
                const columns = [
                    { ...title, card: 'title' },
                    fact('sent', 'Sent'),
                    fact('views', 'Views', { placeholder: 'Not counted' }),
                    fact('likes', 'Likes', { default: 0 }),
                ];
                await show({ columns });
                const [card] = await cards();
                expect(within(card).getAllByRole('term').map(said)).toEqual(['Views', 'Likes']);
            });

            it('selects every card of the page from the toolbar’s checkbox', async () => {
                onPhone();
                await show({ toolbarActions: [remove] });
                await cards();
                await click(await get('checkbox', 'Select page'));
                expect(selected()).toHaveLength(3);
            });

            it('heads its groups a level under the heading above them', async () => {
                for (const [heading, level] of [
                    [undefined, 2],
                    ['Moderation', 3],
                ] as const) {
                    onPhone();
                    await show({ heading }, byStatus);
                    await screen.findByRole('heading', { name: 'Published', level }, { timeout: 5000 });
                    await scene.clear();
                }
            });
        });
    });
}
