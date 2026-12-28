// @vitest-environment jsdom
import {
    trackVisits,
    type Action,
    type Column,
    type RecordActionState,
    type Resource,
    type ResourceRecord,
    type TableQuery,
    type TableWidgetData,
} from '@halogenhq/core';
import translations from '@halogenhq/core/lang/en.json';
import { router } from '@inertiajs/vue3';
import { fireEvent, screen, within } from '@testing-library/vue';
import { settle } from '@ui-sdk/core/testing';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h, nextTick } from 'vue';
import { cleanup, render, showPage } from '@/test/draw';
import { DataTable } from '@/components/table/data-table';
import type { DataTableProps } from '@/components/table/data-table-props';
import TableWidget from '@/components/widgets/table.vue';
import { takeCommits } from '@/test/commits';

// Every schema cell draws through `ColumnCell`, every row through `RecordRow`, the selection's bar through
// `SelectionBar`, and the whole list through `ListTable`.
vi.mock('@/components/columns/column-cell/column-cell.vue', async (original) => {
    const { counted } = await import('@/test/commits');
    const { default: Part } = await original<typeof import('@/components/columns/column-cell/column-cell.vue')>();
    return {
        default: counted<{ record: ResourceRecord; column: Column }>(
            Part,
            ({ record, column }) => `cell ${String(record.id)} ${column.name}`,
        ),
    };
});
vi.mock('@/components/table/data-table-row/record-row.vue', async (original) => {
    const { counted } = await import('@/test/commits');
    const { default: Part } = await original<typeof import('@/components/table/data-table-row/record-row.vue')>();
    return { default: counted<{ value: string }>(Part, ({ value }) => `row ${value}`) };
});
vi.mock('@/components/patterns/selection-bar.vue', async (original) => {
    const { counted } = await import('@/test/commits');
    const { default: Part } = await original<typeof import('@/components/patterns/selection-bar.vue')>();
    return { default: counted(Part, () => 'bar') };
});
vi.mock('@/components/table/data-table/list-table.vue', async (original) => {
    const { counted } = await import('@/test/commits');
    const { default: Part } = await original<typeof import('@/components/table/data-table/list-table.vue')>();
    return { default: counted(Part, () => 'list') };
});

const column = (name: string, label: string) => ({
    component: 'TextColumn',
    name,
    label,
    sortable: false,
    searchable: true,
    toggleable: false,
});

const destroy: Action = { name: 'delete', label: 'Delete', requiresConfirmation: true, color: 'danger' };
const archive: Action = { name: 'archive', label: 'Archive', requiresConfirmation: false };

const resourceWith = (table: Partial<Resource['table']> = {}) =>
    ({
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
            recordActions: [archive],
            toolbarActions: [destroy],
            headerActions: [],
            paginationPageOptions: [10],
            defaultPaginationPageOption: 10,
            maxSelectableRecords: 1000,
            searchable: true,
            ...table,
        },
    }) as unknown as Resource;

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

const posts = [
    { id: 1, title: 'Rust in production', status: 'published' },
    { id: 2, title: 'Draft: async traits', status: 'draft' },
    { id: 3, title: 'Typed forms', status: 'draft' },
];

// What a response brings of the list's records, anew each time, as JSON does.
function recordProps(data: ResourceRecord[] = posts, state = {}) {
    const each = <T>(value: T) => Object.fromEntries(data.map((record) => [String(record.id), value]));
    const props = {
        records: {
            data,
            current_page: 1,
            last_page: 1,
            per_page: 10,
            total: data.length,
            from: 1,
            to: data.length,
            links: [],
        },
        can: each(['view', 'update', 'delete']),
        recordActions: each({ archive: state }),
        bulkActions: each(['delete']),
        recordUrls: null,
        recordVersions: each(1),
        groups: null,
        pageSummaries: null,
        allSummaries: null,
    };
    return JSON.parse(JSON.stringify(props)) as typeof props;
}

const pageWith = (table?: Partial<Resource['table']>) =>
    ({
        props: {
            resource: resourceWith(table),
            ...recordProps(),
            query,
            canCreate: true,
            headerActions: [],
            actionStates: {},
            headerWidgets: [],
            footerWidgets: [],
        },
    }) as unknown as Shown;

type Shown = { props: Record<string, unknown> };

// A partial reload's page, which keeps the props that it didn't ask for as they are.
const reload = (page: Shown, props: Record<string, unknown>): Shown => ({ props: { ...page.props, ...props } });

// The list as its page draws it, with what an answer leaves out as `null` left out.
const on = ({ props: { pageSummaries, allSummaries, ...props } }: Shown) =>
    h(DataTable, {
        ...Object.fromEntries(Object.entries(props).map(([name, value]) => [name, value ?? undefined])),
        summaries: allSummaries === null ? undefined : { page: pageSummaries, all: allSummaries },
        url: '/admin/posts',
    } as unknown as DataTableProps);

const rowBoxes = () => screen.getAllByRole('checkbox', { name: /^Select (?!page)/ });

beforeEach(() => {
    showPage('/admin/posts', { panel: { path: '/admin' } });
    vi.spyOn(router, 'get').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    takeCommits();
    if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
    vi.restoreAllMocks();
    vi.useRealTimers();
});

describe("a long page's rows", () => {
    const long = recordProps(Array.from({ length: 21 }, (_, index) => ({ ...posts[0], id: index + 1 })));

    it('come after its first ones, but all at once as the user comes back, whose scroll needs their height', async () => {
        vi.useFakeTimers();
        const { unmount } = await render(() => on(reload(pageWith(), long)));
        expect(rowBoxes()).toHaveLength(20);
        vi.runOnlyPendingTimers();
        await nextTick();
        expect(rowBoxes()).toHaveLength(21);
        unmount();

        const stop = trackVisits();
        window.dispatchEvent(new PopStateEvent('popstate', { state: { page: {} } }));
        await render(() => on(reload(pageWith(), long)));
        expect(rowBoxes()).toHaveLength(21);
        stop();
    });
});

describe("a list's renders", () => {
    it("are none as the tabs' counts arrive, which the tabs show", async () => {
        const tabs = [
            { name: 'all', label: 'All' },
            { name: 'drafts', label: 'Drafts', badgeCount: true },
        ];
        const page = pageWith({ tabs } as Partial<Resource['table']>);
        const { rerender } = await render(() => on(page));
        await vi.dynamicImportSettled();
        await nextTick();
        expect(screen.getByRole('tab', { name: 'Drafts' }).textContent).toBe('Drafts');
        takeCommits();
        await rerender(() => on(reload(page, { tabCounts: { drafts: 2 } })));
        expect(screen.getByRole('tab', { name: /^Drafts/ }).textContent).toBe('Drafts2');
        expect(takeCommits()).toEqual(['list']);
    });

    it('are none as the summaries of every record arrive, which the footer shows', async () => {
        const words = { ...column('words', 'Words'), summarizers: [{ kind: 'sum' }] };
        const page = reload(pageWith({ columns: [column('title', 'Title'), words] as unknown as Column[] }), {
            allSummaries: undefined,
        });
        const { rerender } = await render(() => on(page));
        await vi.dynamicImportSettled();
        await nextTick();
        const footer = () => screen.getByRole('rowheader', { name: 'All posts' }).closest('tr')!;
        expect(footer().getAttribute('aria-busy')).toBe('true');
        takeCommits();
        await rerender(() => on(reload(page, { allSummaries: { words: { sum: 4200 } } })));
        expect(within(footer()).getByText('4,200')).toBeTruthy();
        expect(takeCommits()).toEqual(['list']);
    });

    it('are none as the user types a search, which it asks for once the input is still', async () => {
        vi.useFakeTimers();
        await render(() => on(pageWith()));
        // The lazy parts of the toolbar settle first.
        await vi.dynamicImportSettled();
        await nextTick();
        expect(takeCommits()).toEqual(expect.arrayContaining(['cell 1 title', 'cell 3 status', 'row 2']));
        const search = screen.getByRole<HTMLInputElement>('textbox', { name: translations['table.search'] });
        for (const typed of ['r', 'ru', 'rust']) await fireEvent.update(search, typed);
        expect(search.value).toBe('rust');
        expect(takeCommits()).toEqual([]);
        expect(router.get).not.toHaveBeenCalled();
        vi.advanceTimersByTime(500);
        await nextTick();
        expect(vi.mocked(router.get).mock.lastCall?.[1]).toMatchObject({ search: 'rust' });
    });

    it("are the checked row and the selection's bar, and none of the cells", async () => {
        await render(() => on(pageWith()));
        // The first selection loads the bar.
        await fireEvent.click(rowBoxes()[0]);
        await screen.findByRole('region', { name: 'Selected posts' });
        takeCommits();
        await fireEvent.click(rowBoxes()[1]);
        expect(screen.getAllByRole('row', { selected: true })).toHaveLength(2);
        expect(takeCommits()).toEqual(['bar', 'row 2']);
    });

    it('are the rows whose record or actions a poll changes', async () => {
        const page = pageWith();
        const { rerender } = await render(() => on(page));
        await vi.dynamicImportSettled();
        await nextTick();
        takeCommits();
        await rerender(() => on(reload(page, recordProps())));
        expect(takeCommits()).toEqual(['list']);

        const published = posts.map((post) => (post.id === 2 ? { ...post, status: 'published' } : post));
        const changed = reload(page, recordProps(published));
        await rerender(() => on(changed));
        expect(within(screen.getAllByRole('row')[2]).getByText('published')).toBeTruthy();
        expect(takeCommits()).toEqual(['cell 2 status', 'cell 2 title', 'list']);

        const refused = recordProps(published);
        refused.recordActions['3'] = { archive: { disabled: true } };
        await rerender(() => on(reload(changed, refused)));
        expect(takeCommits()).toEqual(['cell 3 status', 'cell 3 title', 'list']);
    });

    it('are the relative times alone as a poll brings the same records later', async () => {
        vi.useFakeTimers();
        vi.setSystemTime('2026-03-04T12:00:00Z');
        const page = pageWith({
            columns: [
                column('title', 'Title'),
                { ...column('created_at', 'Created'), format: 'since' },
            ] as unknown as Column[],
        });
        const data = posts.map((post) => ({ ...post, created_at: '2026-03-04T11:55:00Z' }));
        const { rerender } = await render(() => on(reload(page, recordProps(data))));
        await vi.dynamicImportSettled();
        await nextTick();
        expect(screen.getAllByText('5 minutes ago')).toHaveLength(3);
        takeCommits();
        vi.setSystemTime('2026-03-04T12:01:00Z');
        await rerender(() => on(reload(page, recordProps(data))));
        expect(screen.getAllByText('6 minutes ago')).toHaveLength(3);
        expect(takeCommits()).toEqual(['list']);
    });

    it('are the cards that a poll or a checkbox changes', async () => {
        const page = pageWith({
            columnsLayout: [
                { type: 'column', name: 'title' },
                { type: 'column', name: 'status' },
            ],
        });
        const { rerender } = await render(() => on(page));
        await screen.findByText('Typed forms');
        await fireEvent.click(rowBoxes()[0]);
        await screen.findByRole('region', { name: 'Selected posts' });
        takeCommits();
        await fireEvent.click(rowBoxes()[1]);
        const cards = within(screen.getByRole('list', { name: 'Posts' }));
        expect(cards.getAllByRole('listitem').map((card) => card.dataset.state)).toEqual([
            'selected',
            'selected',
            undefined,
        ]);
        expect(takeCommits()).toEqual(['bar']);
        await rerender(() =>
            on(reload(page, recordProps(posts.map((post) => (post.id === 3 ? { ...post, title: 'Forms' } : post))))),
        );
        expect(screen.getByText('Forms')).toBeTruthy();
        expect(takeCommits()).toEqual(['bar', 'cell 3 status', 'cell 3 title', 'list']);
    });

    it("are none of a widget's rows as its poll brings the same table anew", async () => {
        const data = () =>
            ({
                resource: resourceWith({ toolbarActions: [] }),
                ...recordProps(),
                recordUrls: undefined,
                query: { ...query },
                listUrl: '/admin/posts',
                paginated: true,
            }) as unknown as TableWidgetData;
        const widget = (data: TableWidgetData) => h(TableWidget, { data, name: 'latest', prop: 'widget:latest' });
        const { rerender } = await render(() => widget(data()));
        takeCommits();
        await rerender(() => widget(data()));
        expect(takeCommits()).toEqual(['list']);
        expect(screen.getAllByRole('link', { name: 'Open the list' })[0].getAttribute('href')).toBe('/admin/posts');
    });
});

describe('an action that reads the selection', () => {
    it('posts the records selected as it runs, and renders no row but the checked one in between', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const merge = { ...archive, selectedRecordsField: 'posts' };
        await render(() => on(pageWith({ recordActions: [merge], selectable: true })));
        const button = () => screen.getAllByRole('button', { name: 'Archive' })[2];
        expect(button().getAttribute('aria-disabled')).toBe('true');
        await fireEvent.click(rowBoxes()[0]);
        expect(button().getAttribute('aria-disabled')).not.toBe('true');
        await screen.findByRole('region', { name: 'Selected posts' });
        takeCommits();
        await fireEvent.click(rowBoxes()[1]);
        expect(takeCommits()).toEqual(['bar', 'row 2']);
        await fireEvent.click(button());
        expect(post).toHaveBeenCalledWith('/admin/posts/3/actions/archive', { posts: ['1', '2'] }, expect.anything());
    });
});

describe("the rows' popups", () => {
    const texts = ['One', 'Two', 'Three'];
    const rows = () => screen.getAllByRole('row').slice(1);
    const buttons = (row: HTMLElement) => within(row).getAllByRole('button');
    const descriptionOf = (trigger: HTMLElement) =>
        document.getElementById(trigger.getAttribute('aria-describedby') ?? '')?.textContent;

    async function renderRows(table: Partial<Resource['table']>, states: Record<string, RecordActionState>[]) {
        const pageOf = (states: Record<string, RecordActionState>[]) =>
            reload(pageWith(table), {
                recordActions: Object.fromEntries(states.map((state, at) => [posts[at].id, state])),
            });
        const { rerender } = await render(() => on(pageOf(states)));
        await vi.dynamicImportSettled();
        await nextTick();
        return async (states: Record<string, RecordActionState>[]) => await rerender(() => on(pageOf(states)));
    }

    // Each row's Status cell has the column's tooltip, and its action the text that its state gives.
    const withTips = {
        columns: [column('title', 'Title'), { ...column('status', 'Status'), tooltip: 'Where it stands' }],
        recordActions: [{ ...archive, icon: 'archive' }],
    } as unknown as Partial<Resource['table']>;

    it('are one tooltip, which a pointer that crosses the rows moves, mounting nothing in them', async () => {
        await renderRows(
            withTips,
            texts.map((tooltip) => ({ archive: { tooltip } })),
        );
        const tooltip = screen.getByRole('tooltip', { hidden: true });
        const mounts = new MutationObserver(() => {});
        mounts.observe(screen.getByRole('table'), { childList: true, subtree: true });
        for (const [index, row] of rows().entries()) {
            for (const [place, text] of ['Where it stands', texts[index]].entries()) {
                const trigger = buttons(row)[place];
                await fireEvent.pointerEnter(trigger);
                expect(tooltip.textContent).toBe(text);
                await fireEvent.pointerLeave(trigger);
            }
        }
        expect(mounts.takeRecords()).toEqual([]);
        expect(screen.getByRole('tooltip', { hidden: true })).toBe(tooltip);
        // Each trigger keeps its description, whichever the tooltip is on.
        expect(rows().map((row) => buttons(row).map(descriptionOf))).toEqual(
            texts.map((text) => ['Where it stands', text]),
        );
    });

    it('put their text in the tooltip in the frame that opens it, so that it never grows over its trigger', async () => {
        await renderRows(
            withTips,
            texts.map((tooltip) => ({ archive: { tooltip } })),
        );
        const tooltip = screen.getByRole('tooltip', { hidden: true });
        let text: string | null = null;
        requestAnimationFrame(() => (text = tooltip.textContent));
        await fireEvent.pointerEnter(buttons(rows()[0])[1]);
        await new Promise(requestAnimationFrame);
        expect(text).toBe(texts[0]);
    });

    it('are one popover for the reasons of the disabled actions, which a tap opens', async () => {
        await renderRows(
            withTips,
            texts.map((tooltip) => ({ archive: { disabled: true, tooltip } })),
        );
        for (const [index, row] of rows().entries()) {
            await fireEvent.click(buttons(row)[1]);
            expect(await screen.findByText(texts[index], { selector: '[role=dialog]' })).toBeTruthy();
            expect(screen.getAllByRole('dialog')).toHaveLength(1);
        }
    });

    const feature: Action = { name: 'feature', label: 'Feature', requiresConfirmation: false };
    const withMenu = { recordActions: [archive, feature] };
    const menuOf = (row: HTMLElement) => within(row).getByRole('button', { name: /^Open actions for / });
    const press = async (element: HTMLElement) => {
        await fireEvent.click(element);
        await nextTick();
    };

    it('are one menu, which shows and runs the actions of the row that opens it, and hands it the focus back', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        await renderRows(withMenu, [
            { feature: {} },
            { feature: { label: 'Unfeature' } },
            { archive: {}, feature: {} },
        ]);
        for (const [index, label] of ['Feature', 'Unfeature', 'Feature'].entries()) {
            const trigger = menuOf(rows()[index]);
            // As a click does, which `fireEvent` leaves out.
            trigger.focus();
            await nextTick();
            await press(trigger);
            expect(rows().map((row) => menuOf(row).getAttribute('aria-expanded'))).toEqual(
                rows().map((_, at) => String(at === index)),
            );
            expect(within(screen.getByRole('menu')).getByRole('menuitem').textContent).toBe(label);
            await press(screen.getByRole('menuitem'));
            await settle();
            await nextTick();
            expect(post).toHaveBeenLastCalledWith(
                `/admin/posts/${posts[index].id}/actions/feature`,
                {},
                expect.anything(),
            );
            expect(document.activeElement).toBe(trigger);
        }
    });

    it('follow a row that a poll changes while its menu is open', async () => {
        const answer = await renderRows(withMenu, [{ feature: {} }, { feature: {} }]);
        await press(menuOf(rows()[0]));
        await answer([{ archive: {}, feature: { label: 'Unfeature' } }, { feature: {} }]);
        expect(screen.getByRole('menuitem').textContent).toBe('Unfeature');
    });
});
