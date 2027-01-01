// @vitest-environment jsdom
import type {
    Records,
    RecordAbilities,
    RecordActionsPosition,
    Resource,
    ResourceRecord,
    TableQuery,
} from '@halogenhq/core';
import { router } from '@inertiajs/svelte';
import { fireEvent, screen, within } from '@testing-library/svelte';
import { box, cleanup, render, showPage } from '@/test/draw.svelte';
import { part } from '@/test/parts';
import { tick } from 'svelte';
import { afterEach, beforeEach, describe, expect, it, onTestFinished, vi } from 'vitest';
import ListActions from '@/components/list-actions.svelte';
import DataTable from '@/components/table/data-table.svelte';
import type { DataTableProps } from '@/components/table/data-table-props';

// Inertia's infinite scroll needs the app's context, which the table's own tests leave out.
vi.mock('@/components/table/data-table-scroll.svelte', () => import('@/test/children.svelte'));

const column = (name: string, label: string) => ({
    component: 'TextColumn',
    name,
    label,
    sortable: false,
    searchable: false,
    toggleable: false,
});

function resource(position?: RecordActionsPosition, table: Partial<Resource['table']> = {}): Resource {
    return {
        version: 1,
        slug: 'posts',
        modelLabel: 'post',
        pluralModelLabel: 'posts',
        navigationLabel: 'Posts',
        recordRouteKeyName: 'id',
        recordTitleAttribute: 'title',
        table: {
            columns: [column('title', 'Title'), column('status', 'Status')],
            filters: [],
            filtersLayout: 'dropdown',
            recordActions: [{ type: 'action', name: 'edit', label: 'Edit', isBuiltin: true }],
            toolbarActions: [{ type: 'action', name: 'delete', label: 'Delete', isBuiltin: true }],
            headerActions: [],
            paginationPageOptions: [10],
            defaultPaginationPageOption: 10,
            recordActionsPosition: position,
            ...table,
        },
    } as unknown as Resource;
}

const data: ResourceRecord[] = [
    { id: 1, title: 'Rust in production', status: 'published' },
    { id: 2, title: 'Draft: async traits', status: 'draft' },
];

const records = {
    data,
    current_page: 1,
    last_page: 1,
    per_page: 10,
    total: 2,
    from: 1,
    to: 2,
    links: [],
} as unknown as Records;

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

async function renderTable(
    position?: RecordActionsPosition,
    table: Partial<Resource['table']> = {},
    props: Partial<DataTableProps> = {},
    slots: Parameters<typeof part>[2] = {},
) {
    const keys = Object.fromEntries(data.map((record) => [String(record.id), record]));
    await render(() =>
        part(
            DataTable,
            {
                resource: resource(position, table),
                records,
                can: Object.fromEntries(Object.keys(keys).map((key) => [key, ['view', 'update']])) as RecordAbilities,
                recordActions: Object.fromEntries(Object.keys(keys).map((key) => [key, { edit: {} }])),
                bulkActions: Object.fromEntries(Object.keys(keys).map((key) => [key, ['delete']])),
                query,
                ...props,
            },
            slots,
        ),
    );
    return screen.queryByRole('table')!;
}

beforeEach(() => {
    showPage('/admin/posts', { panel: { path: '/admin', navigation: [] } });
    vi.spyOn(router, 'get').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

describe('the table’s chrome', () => {
    it('marks its header, rows and cells with the frozen CSS hooks, a selected row selected', async () => {
        const table = await renderTable();
        expect(table.querySelector('thead')?.hasAttribute('data-halogen-table-header')).toBe(true);
        const [row] = within(table).getAllByRole('row').slice(1);
        expect(row.getAttribute('data-halogen-table-row')).toBe('');
        expect(row.getAttribute('data-halogen-state')).toBe('unselected');
        const cells = [...row.children];
        expect(cells.every((cell) => cell.hasAttribute('data-halogen-table-cell'))).toBe(true);
        expect(cells.some((cell) => cell.getAttribute('data-halogen-table-cell') === 'title')).toBe(true);
        await fireEvent.click(within(row).getByRole('checkbox'));
        expect(row.getAttribute('data-halogen-state')).toBe('selected');
    });
});

// Shows the table as a phone does, below `sm`.

describe('pages and selection', () => {
    it('keeps the focus in a row of a list that scrolls infinitely as the rest of its code loads', async () => {
        const table = await renderTable(undefined, { infiniteScroll: true });
        const row = within(table).getAllByRole('row')[1];
        row.focus();
        await vi.dynamicImportSettled();
        await tick();
        expect(document.activeElement).toBe(row);
        expect(row.isConnected).toBe(true);
    });
});

describe('what a list lines up', () => {
    it('gives an arrow to the rows that have something to show, and no column to a page without one', async () => {
        await renderTable(
            undefined,
            {},
            { canExpand: ({ id }) => id === 1 },
            { expansion: () => part('p', {}, 'What changed') },
        );
        const [arrow, ...others] = await screen.findAllByRole('button', { name: /^Show more of/ });
        expect(others).toEqual([]);
        await fireEvent.click(arrow);
        expect(screen.getByText('What changed')).toBeTruthy();
        const columns = screen.getAllByRole('columnheader').length;
        cleanup();
        await renderTable(undefined, {}, { canExpand: () => false }, { expansion: () => part('p', {}, '') });
        expect(screen.getAllByRole('columnheader')).toHaveLength(columns - 1);
    });
});

describe('the query that the browser remembers', () => {
    const KEY = 'halogen:list:guest:/admin/posts';
    const arriveAt = (url: string) => window.history.replaceState(null, '', url);
    let visits: () => unknown[];
    beforeEach(() => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        visits = () => visit.mock.calls.map(([url]) => url);
    });
    afterEach(() => {
        localStorage.clear();
        arriveAt('/');
    });

    const defaultView = (search: string) => ({
        views: [
            {
                id: '1',
                name: 'Drafts',
                state: { query: search, layout: null },
                shared: false,
                isDefault: true,
                isOwn: true,
            },
        ],
        canShare: false,
    });

    it('is forgotten as the user clears it', async () => {
        const at = (query: TableQuery) => part(DataTable, { resource: resource(), records, can: {}, query });
        arriveAt('/admin/posts?search=rust');
        const { rerender } = await render(() => at(query));
        expect(localStorage.getItem(KEY)).toBe('search=rust');
        arriveAt('/admin/posts');
        await rerender(() => at({ ...query }));
        expect(visits()).toEqual([]);
        expect(localStorage.getItem(KEY)).toBeNull();
    });

    it("gives way to the user's default view, which the server opens the bare list with", async () => {
        const { rerender } = await render(() => part(DataTable, { resource: resource(), records, can: {}, query }));
        arriveAt('/admin/posts?search=rust');
        await rerender(() => part(DataTable, { resource: resource(), records, can: {}, query: { ...query } }));
        expect(localStorage.getItem(KEY)).toBe('search=rust');
        const savedViews = defaultView('tab=drafts');
        await rerender(() => part(DataTable, { resource: resource(), records, can: {}, query, savedViews }));
        expect(localStorage.getItem(KEY)).toBeNull();
        expect(visits()).toEqual([]);
        cleanup();

        // Saved in another browser, so this one's link still carried its last query.
        localStorage.setItem(KEY, 'search=rust');
        await renderTable(undefined, {}, { savedViews });
        expect(visits()).toEqual(['/admin/posts']);
        expect(localStorage.getItem(KEY)).toBeNull();
    });
});

describe('the rows’ actions and measures', () => {
    // B1: the list's table stays mounted as its tabs' code loads.
    it('keeps the table of a tabbed list mounted as the tabs load', async () => {
        const table = await renderTable(undefined, {
            tabs: [
                { name: 'all', label: 'All' },
                { name: 'drafts', label: 'Drafts' },
            ],
        } as Partial<Resource['table']>);
        await vi.dynamicImportSettled();
        await tick();
        expect(table.isConnected).toBe(true);
        expect(screen.getByRole('tab', { name: 'All' }).getAttribute('aria-selected')).toBe('true');
        expect(screen.getByRole('tabpanel', { name: 'All' }).contains(table)).toBe(true);
    });

    // Every cell inherits an offset, so each write styles and lays out the whole table again.
    it('writes no offset while the pinned columns render where they stick', async () => {
        vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue(new DOMRect(0, 0, 40, 40));
        const table = await renderTable();
        expect(getComputedStyle(within(table).getAllByRole('columnheader')[1]).insetInlineStart).toBe('40px');
        expect(table.parentElement!.hasAttribute('style')).toBe(false);
    });

    // B15: the scroller's own size measures the pinned columns again, as a table resized after it mounted needs.
    it('measures the pinned columns again in the frame after the scroller resizes', async () => {
        const observers: { callback: ResizeObserverCallback; elements: Element[] }[] = [];
        vi.stubGlobal(
            'ResizeObserver',
            class {
                elements: Element[] = [];
                constructor(callback: ResizeObserverCallback) {
                    observers.push({ callback, elements: this.elements });
                }
                observe(element: Element) {
                    this.elements.push(element);
                }
                unobserve() {}
                disconnect() {}
            },
        );
        try {
            const scroller = (await renderTable()).parentElement!;
            expect(scroller.style.getPropertyValue('--pin-start-1')).toBe('0px');
            vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue({
                width: 40,
            } as DOMRect);
            for (const observer of observers.filter(({ elements }) => elements.includes(scroller)))
                observer.callback([], observer as unknown as ResizeObserver);
            await tick();
            expect(scroller.style.getPropertyValue('--pin-start-1')).toBe('0px');
            await new Promise(requestAnimationFrame);
            expect(scroller.style.getPropertyValue('--pin-start-1')).toBe('40px');
        } finally {
            vi.unstubAllGlobals();
        }
    });
});

describe('the footer', () => {
    // T49.7: the table is built once, with the features that search in the browser, which fold accents as the server.
    it("searches a client-side table from its first paint, as the server's search folds accents", async () => {
        await renderTable(
            undefined,
            { clientSide: true, columns: [{ ...column('title', 'Title'), searchable: true }] } as Partial<
                Resource['table']
            >,
            {
                records: {
                    ...records,
                    data: [
                        { id: 1, title: 'Hà Nội meetup' },
                        { id: 2, title: 'Rust night' },
                    ],
                } as unknown as Records,
                query: { ...query, search: 'ha noi' },
            },
        );
        await tick();
        expect(screen.queryByText('Rust night'), 'no paint shows a record that the search leaves out').toBeNull();
        await vi.dynamicImportSettled();
        await tick();
        const rows = within(await screen.findByRole('table')).getAllByRole('row');
        expect(rows).toHaveLength(2);
        expect(within(rows[1]!).getByText('Hà Nội meetup')).not.toBeNull();
    });
});

describe('a table too narrow for its columns', () => {
    const publish = { type: 'action', name: 'publish', label: 'Publish' };
    const edit = { type: 'action', name: 'edit', label: 'Edit' };
    const box = () => screen.getByRole('table').parentElement!;
    const measure = async () => (await box()).style.getPropertyValue('--title-measure');
    const isTight = () => screen.getByRole('table').hasAttribute('data-tight');
    // Its titles take 300 px and may give up 28, and the gaps 80.
    const renderIn = (width: number, needed: number) => {
        vi.spyOn(HTMLElement.prototype, 'clientWidth', 'get').mockReturnValue(width);
        vi.spyOn(HTMLElement.prototype, 'offsetWidth', 'get').mockReturnValue(300);
        vi.spyOn(HTMLElement.prototype, 'scrollWidth', 'get').mockImplementation(function (this: HTMLElement) {
            const title = Number.parseFloat(this.style?.getPropertyValue('--title-measure') || '300');
            return needed - (300 - title) - (this.querySelector('table[data-tight]') ? 80 : 0);
        });
    };
    const renderNarrow = async (width: number, needed: number) => {
        renderIn(width, needed);
        await renderTable(
            undefined,
            { recordActions: [publish, edit] } as unknown as Partial<Resource['table']>,
            {
                recordActions: { 1: { publish: {}, edit: {} }, 2: { publish: {}, edit: {} } },
            } as Partial<DataTableProps>,
        );
    };

    // The list's box at a window of 1440, 1300 and 1024 with the sidebar open.
    it.each([1126, 986, 710])("keeps a row's visible action beside its menu in %i px", async (width) => {
        await renderNarrow(width, 1180);
        expect(screen.getAllByRole('button', { name: 'Publish' })).toHaveLength(2);
        const [menu] = screen.getAllByRole('button', { name: /^Open actions for / });
        await fireEvent.click(menu);
        expect(await screen.findByRole('menuitem', { name: 'Edit' })).toBeTruthy();
        expect(screen.queryByRole('menuitem', { name: 'Publish' })).toBeNull();
    });

    it('leaves a table that fits as it is', async () => {
        await renderNarrow(1180, 1180);
        expect(await measure()).toBe('');
        expect(isTight()).toBe(false);
    });

    it('takes from the gaps first, then from the titles down to a readable width, and then scrolls', async () => {
        await renderNarrow(1126, 1180);
        expect(await measure()).toBe('');
        expect(isTight()).toBe(true);
        cleanup();
        await renderNarrow(1090, 1180);
        expect(await measure()).toBe('290px');
        cleanup();
        await renderNarrow(710, 1180);
        expect(await measure()).toBe('272px');
        expect((await box()).scrollWidth).toBeGreaterThan((await box()).clientWidth);
        const cell = screen.getAllByRole('button', { name: 'Publish' })[0]!.closest('td')!;
        expect(cell.dataset.pinned).toBe('end');
    });

    // A cell's control or value may come after the paint.
    it('stays as it is while a cell grows, and fits anew as the box changes', async () => {
        onTestFinished(() => void vi.unstubAllGlobals());
        const resized: (() => void)[] = [];
        vi.stubGlobal(
            'ResizeObserver',
            class {
                constructor(callback: () => void) {
                    resized.push(callback);
                }
                observe() {}
                disconnect() {}
            },
        );
        const resize = async (width: number, needed: number) => {
            renderIn(width, needed);
            resized.forEach((callback) => callback());
            await tick();
        };
        await renderNarrow(1180, 1180);
        await resize(1180, 1200);
        expect(isTight()).toBe(false);
        await resize(1110, 1200);
        expect(isTight()).toBe(true);
        expect(await measure()).toBe('290px');
        await resize(1200, 1200);
        expect(isTight()).toBe(false);
        expect(await measure()).toBe('');
    });
});

describe('the empty state', () => {
    it('moves its one New button between the empty state and the header, and keeps the focus and a paused refresh, as records come and go', async () => {
        const none = { ...records, data: [], total: 0, from: null, to: null } as unknown as Records;
        const table = { searchable: true, pollingInterval: 60_000, pollingToggle: true };
        const page = { resource: resource(undefined, table), canCreate: true };
        const list = box({ records: none, query });
        const show = async (shown: Records, asked: TableQuery) => {
            list.current = { records: shown, query: asked };
            const states = { headerActions: [], actionStates: {} };
            showPage('/admin/posts', {
                panel: { path: '/admin', navigation: [] },
                ...page,
                ...states,
                ...list.current,
            });
            await tick();
        };
        await show(none, query);
        const header = document.body.appendChild(document.createElement('header'));
        onTestFinished(() => header.remove());
        header.append((await render(() => part(ListActions))).container);
        await render(() => part(DataTable, { ...page, ...list.current, can: {}, recordActions: {}, bulkActions: {} }));
        const inHeader = () =>
            screen.getAllByRole('link', { name: 'New post' }).map((link) => !!link.closest('header'));
        await screen.findByText('No posts yet');
        expect(inHeader()).toEqual([false]);
        expect(screen.queryByRole('textbox', { name: 'Search' })).toBeNull();
        await fireEvent.click(await screen.findByRole('button', { name: 'Pause live updates' }));

        screen.getByRole('link', { name: 'New post' }).focus();
        await show(records, query);
        expect(document.activeElement?.tagName, 'on the first record').toBe('CAPTION');
        expect(await screen.findByRole('textbox', { name: 'Search' })).toBeTruthy();
        expect(inHeader()).toEqual([true]);
        expect(screen.getByRole('button', { name: 'Resume live updates' })).toBeTruthy();

        await show(none, { ...query, search: 'nothing' });
        expect(await screen.findByRole('button', { name: 'Clear search and filters' })).toBeTruthy();
        expect(screen.getByRole('textbox', { name: 'Search' })).toBeTruthy();
        expect(inHeader()).toEqual([true]);

        screen.getByRole('textbox', { name: 'Search' }).focus();
        await show(none, query);
        expect(document.activeElement?.tagName, 'as the search goes').toBe('CAPTION');
        await screen.findByText('No posts yet');
        expect(inHeader()).toEqual([false]);
        expect(screen.getByRole('button', { name: 'Resume live updates' })).toBeTruthy();
    });
});
