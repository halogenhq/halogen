// @vitest-environment jsdom
import {
    trackVisits,
    type Action,
    type Column,
    type RecordActionState,
    type ResourceRecord,
    type Resource,
    type TableQuery,
    type TableWidgetData,
} from '@halogenhq/core';
import { router } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { settle } from '@ui-sdk/core/testing';
import type { ComponentProps, ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import { TableWidget } from '@/components/widgets/table';
import { PanelProvider } from '@/lib/panel-context';
import Index from '@/pages/Resources/Index';
import { english } from '@/test/catalog';
import { takeCommits } from '@/test/commits';
import { PageContext, reload, type SharedPage } from '@/test/page';

vi.mock('@inertiajs/react', async (original) => ({
    ...(await original<typeof import('@inertiajs/react')>()),
    usePage: (await import('@/test/page')).usePage,
    // Inertia's own reads the app's page, which the test leaves out.
    Deferred: ({ children }: { children: ReactNode }) => children,
}));
vi.unmock('@/lib/panel-context');

// The list's own renders, as a commit of `list` may be of a part in it alone.
const renders = vi.hoisted(() => ({ list: 0 }));
vi.mock('@/components/table/use-list-table', async (original) => {
    const actual = await original<typeof import('@/components/table/use-list-table')>();
    return {
        ...actual,
        useListTable: (options: Parameters<typeof actual.useListTable>[0]) => {
            renders.list += 1;
            return actual.useListTable(options);
        },
    };
});

// Every schema cell draws through `ColumnCell`, every row through `RecordRow`, the selection's bar through
// `SelectionBar`, the whole list through `ListFrame`, the page's actions through `ResourceHeaderActions`, and the
// widget through `StatsOverviewWidget`.
vi.mock('@/components/columns/column-cell', async (original) => {
    const actual = await original<typeof import('@/components/columns/column-cell')>();
    const { counted } = await import('@/test/commits');
    return {
        ...actual,
        ColumnCell: counted(actual.ColumnCell, ({ record, column }) => `cell ${record.id} ${column.name}`),
    };
});
vi.mock('@/components/table/data-table-row', async (original) => {
    const actual = await original<typeof import('@/components/table/data-table-row')>();
    const { counted } = await import('@/test/commits');
    return { ...actual, RecordRow: counted(actual.RecordRow, ({ value }) => `row ${value}`) };
});
vi.mock('@/components/patterns/selection-bar', async (original) => {
    const actual = await original<typeof import('@/components/patterns/selection-bar')>();
    const { counted } = await import('@/test/commits');
    return { ...actual, SelectionBar: counted(actual.SelectionBar, () => 'bar') };
});
vi.mock('@/components/table/list-frame', async (original) => {
    const actual = await original<typeof import('@/components/table/list-frame')>();
    const { counted } = await import('@/test/commits');
    return { ...actual, ListFrame: counted(actual.ListFrame, () => 'list') };
});
vi.mock('@/components/actions/header-actions', async (original) => {
    const actual = await original<typeof import('@/components/actions/header-actions')>();
    const { counted } = await import('@/test/commits');
    return { ...actual, ResourceHeaderActions: counted(actual.ResourceHeaderActions, () => 'page actions') };
});
vi.mock('@/components/widgets/stats-overview', async (original) => {
    const actual = await original<typeof import('@/components/widgets/stats-overview')>();
    const { counted } = await import('@/test/commits');
    return { ...actual, StatsOverviewWidget: counted(actual.StatsOverviewWidget, () => 'widget') };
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
    const each = <T,>(value: T) => Object.fromEntries(data.map((record) => [String(record.id), value]));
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
        component: 'Halogen/Resources/Index',
        url: '/admin/posts',
        version: null,
        props: {
            panel: { path: '/admin', locale: 'en', catalogUrl: english, formattingLocale: 'en', timezone: 'UTC' },
            auth: { user: null },
            resource: resourceWith(table),
            ...recordProps(),
            query,
            canCreate: true,
            headerActions: [],
            actionStates: {},
            headerWidgets: [],
            footerWidgets: [],
        },
    }) as unknown as SharedPage;

// The page's component takes its props as Inertia's app gives them.
const on = (page: SharedPage, header?: ReactNode) => (
    <PageContext value={page}>
        <PanelProvider>
            {header}
            <Index {...(page.props as unknown as ComponentProps<typeof Index>)} />
        </PanelProvider>
    </PageContext>
);

// With the actions that the page gives its layout, which Inertia asks for with each answer.
function withHeader(page: SharedPage) {
    const [, layout] = Index.layout(page.props as unknown as Parameters<typeof Index.layout>[0]);
    return on(page, layout.actions);
}

function takeListRenders() {
    const { list } = renders;
    renders.list = 0;
    return list;
}

const rowBoxes = () => screen.getAllByRole('checkbox', { name: /^Select (?!page)/ });

beforeEach(() => {
    vi.spyOn(router, 'get').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    takeCommits();
    takeListRenders();
    if (vi.isFakeTimers()) vi.runOnlyPendingTimers();
    vi.restoreAllMocks();
    vi.useRealTimers();
});

describe("a list's renders", () => {
    it('are one as a page of rows arrives, and a second for the rest of a long one', async () => {
        const { unmount } = render(on(pageWith()));
        await act(() => vi.dynamicImportSettled());
        expect(takeListRenders()).toBe(1);
        unmount();
        const long = Array.from({ length: 21 }, (_, index) => ({ ...posts[0], id: index + 1 }));
        render(on(reload(pageWith(), recordProps(long))));
        expect(rowBoxes()).toHaveLength(21);
        expect(takeListRenders()).toBe(2);
    });

    it('are one as the user comes back to a long page, whose scroll needs the height of every row', async () => {
        const stop = trackVisits();
        window.dispatchEvent(new PopStateEvent('popstate', { state: { page: {} } }));
        const long = Array.from({ length: 21 }, (_, index) => ({ ...posts[0], id: index + 1 }));
        render(on(reload(pageWith(), recordProps(long))));
        expect(rowBoxes()).toHaveLength(21);
        expect(takeListRenders()).toBe(1);
        stop();
    });

    it("are none as the tabs' counts arrive, which the tabs show", async () => {
        const tabs = [
            { name: 'all', label: 'All' },
            { name: 'drafts', label: 'Drafts', badgeCount: true },
        ];
        const page = pageWith({ tabs } as Partial<Resource['table']>);
        const { rerender } = render(on(page));
        await act(() => vi.dynamicImportSettled());
        expect(screen.getByRole('tab', { name: 'Drafts' }).textContent).toBe('Drafts');
        takeCommits();
        takeListRenders();
        rerender(on(reload(page, { tabCounts: { drafts: 2 } })));
        expect(screen.getByRole('tab', { name: /^Drafts/ }).textContent).toBe('Drafts2');
        expect(takeListRenders()).toBe(0);
        expect(takeCommits()).toEqual(['list']);
    });

    it('are none as the summaries of every record arrive, which the footer shows', async () => {
        const words = { ...column('words', 'Words'), summarizers: [{ kind: 'sum' }] };
        const page = reload(pageWith({ columns: [column('title', 'Title'), words] as unknown as Column[] }), {
            allSummaries: undefined,
        });
        const { rerender } = render(on(page));
        await act(() => vi.dynamicImportSettled());
        const footer = () => screen.getByRole('rowheader', { name: 'All posts' }).closest('tr')!;
        expect(footer().getAttribute('aria-busy')).toBe('true');
        takeCommits();
        takeListRenders();
        rerender(on(reload(page, { allSummaries: { words: { sum: 4200 } } })));
        expect(within(footer()).getByText('4,200')).toBeTruthy();
        expect(takeListRenders()).toBe(0);
        expect(takeCommits()).toEqual(['list']);
    });

    it('are its toolbar alone as the user types a search, which it asks for once the input is still', async () => {
        vi.useFakeTimers();
        render(on(pageWith()));
        // The lazy parts of the toolbar settle first.
        await act(() => vi.dynamicImportSettled());
        expect(takeCommits()).toEqual(expect.arrayContaining(['cell 1 title', 'cell 3 status', 'row 2']));
        const search = screen.getByRole<HTMLInputElement>('textbox', { name: translations['table.search'] });
        for (const typed of ['r', 'ru', 'rust']) fireEvent.input(search, { target: { value: typed } });
        expect(search.value).toBe('rust');
        expect(takeCommits()).toEqual(['list']);
        expect(router.get).not.toHaveBeenCalled();
        await act(async () => {
            vi.advanceTimersByTime(500);
        });
        expect(vi.mocked(router.get).mock.lastCall?.[1]).toMatchObject({ search: 'rust' });
    });

    it("are none as the navigation's badges arrive, nor its widgets' and its header's", async () => {
        const page = reload(pageWith(), {
            headerWidgets: [{ name: 'overview', component: 'StatsOverviewWidget' }],
            'widget:overview': { stats: [{ label: 'Drafts', value: 2 }] },
        });
        const { rerender } = render(withHeader(page));
        await act(() => vi.dynamicImportSettled());
        expect(screen.getByRole('link', { name: 'New post' })).toBeTruthy();
        expect(takeCommits()).toEqual(expect.arrayContaining(['list', 'page actions', 'widget']));
        const answered = reload(page, { navigationBadges: { '/admin/comments': { label: '3' } } });
        rerender(withHeader(answered));
        expect(takeCommits()).toEqual([]);

        rerender(withHeader(reload(answered, { 'widget:overview': { stats: [{ label: 'Drafts', value: 5 }] } })));
        expect(screen.getByText('5')).toBeTruthy();
        expect(takeCommits()).toEqual(['widget']);
    });

    it("are the checked row and the selection's bar, and none of the cells", async () => {
        render(on(pageWith()));
        // The first selection loads the bar.
        fireEvent.click(rowBoxes()[0]);
        await screen.findByRole('region', { name: 'Selected posts' });
        takeCommits();
        takeListRenders();
        fireEvent.click(rowBoxes()[1]);
        expect(screen.getAllByRole('row', { selected: true })).toHaveLength(2);
        expect(takeCommits()).toEqual(['bar', 'list', 'row 2']);
        expect(takeListRenders()).toBe(0);
    });

    it('are the rows whose record or actions a poll changes', async () => {
        const page = pageWith();
        const { rerender } = render(on(page));
        await act(() => vi.dynamicImportSettled());
        takeCommits();
        rerender(on(reload(page, recordProps())));
        expect(takeCommits()).toEqual(['list']);

        const published = posts.map((post) => (post.id === 2 ? { ...post, status: 'published' } : post));
        const changed = reload(page, recordProps(published));
        rerender(on(changed));
        expect(within(screen.getAllByRole('row')[2]).getByText('published')).toBeTruthy();
        expect(takeCommits()).toEqual(['cell 2 status', 'cell 2 title', 'list', 'row 2']);

        const refused = recordProps(published);
        refused.recordActions['3'] = { archive: { disabled: true } };
        rerender(on(reload(changed, refused)));
        expect(takeCommits()).toEqual(['cell 3 status', 'cell 3 title', 'list', 'row 3']);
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
        const { rerender } = render(on(reload(page, recordProps(data))));
        await act(() => vi.dynamicImportSettled());
        expect(screen.getAllByText('5 minutes ago')).toHaveLength(3);
        takeCommits();
        vi.setSystemTime('2026-03-04T12:01:00Z');
        rerender(on(reload(page, recordProps(data))));
        expect(screen.getAllByText('6 minutes ago')).toHaveLength(3);
        expect(takeCommits().filter((name) => name.startsWith('cell'))).toEqual([
            'cell 1 created_at',
            'cell 2 created_at',
            'cell 3 created_at',
        ]);
    });

    it('are the cards that a poll or a checkbox changes', async () => {
        const page = pageWith({
            columnsLayout: [
                { type: 'column', name: 'title' },
                { type: 'column', name: 'status' },
            ],
        });
        const { rerender } = render(on(page));
        await screen.findByText('Typed forms');
        fireEvent.click(rowBoxes()[0]);
        await screen.findByRole('region', { name: 'Selected posts' });
        takeCommits();
        fireEvent.click(rowBoxes()[1]);
        const cards = within(screen.getByRole('list', { name: 'Posts' }));
        expect(cards.getAllByRole('listitem').map((card) => card.dataset.state)).toEqual([
            'selected',
            'selected',
            undefined,
        ]);
        expect(takeCommits()).toEqual(['bar', 'list']);
        rerender(
            on(reload(page, recordProps(posts.map((post) => (post.id === 3 ? { ...post, title: 'Forms' } : post))))),
        );
        expect(screen.getByText('Forms')).toBeTruthy();
        expect(takeCommits()).toEqual(['bar', 'cell 3 status', 'cell 3 title', 'list']);
    });

    it("are none of a widget's rows as its poll brings the same table anew", () => {
        const page = pageWith();
        const data = () =>
            ({
                resource: resourceWith({ toolbarActions: [] }),
                ...recordProps(),
                recordUrls: undefined,
                query: { ...query },
                listUrl: '/admin/posts',
                paginated: true,
            }) as unknown as TableWidgetData;
        const widget = (data: TableWidgetData) => (
            <PageContext value={page}>
                <PanelProvider>
                    <TableWidget data={data} name="latest" prop="widget:latest" />
                </PanelProvider>
            </PageContext>
        );
        const { rerender } = render(widget(data()));
        takeCommits();
        rerender(widget(data()));
        expect(takeCommits()).toEqual(['list']);
        expect(screen.getAllByRole('link', { name: 'Open the list' })[0].getAttribute('href')).toBe('/admin/posts');
    });
});

describe('an action that reads the selection', () => {
    it('posts the records selected as it runs, and renders no row but the checked one in between', async () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const merge = { ...archive, selectedRecordsField: 'posts' };
        render(on(pageWith({ recordActions: [merge], selectable: true })));
        const button = () => screen.getAllByRole('button', { name: 'Archive' })[2];
        expect(button().getAttribute('aria-disabled')).toBe('true');
        fireEvent.click(rowBoxes()[0]);
        expect(button().getAttribute('aria-disabled')).not.toBe('true');
        await screen.findByRole('region', { name: 'Selected posts' });
        takeCommits();
        fireEvent.click(rowBoxes()[1]);
        expect(takeCommits()).toEqual(['bar', 'list', 'row 2']);
        fireEvent.click(button());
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
        const { rerender } = render(on(pageOf(states)));
        await act(() => vi.dynamicImportSettled());
        return (states: Record<string, RecordActionState>[]) => rerender(on(pageOf(states)));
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
                fireEvent.pointerEnter(trigger);
                expect(tooltip.textContent).toBe(text);
                fireEvent.pointerLeave(trigger);
            }
        }
        expect(mounts.takeRecords()).toEqual([]);
        expect(screen.getByRole('tooltip', { hidden: true })).toBe(tooltip);
        // Each trigger keeps its description, whichever the tooltip is on.
        expect(rows().map((row) => buttons(row).map(descriptionOf))).toEqual(
            texts.map((text) => ['Where it stands', text]),
        );
    });

    it('put their text in the tooltip before it opens, so that it never grows over its trigger', async () => {
        await renderRows(
            withTips,
            texts.map((tooltip) => ({ archive: { tooltip } })),
        );
        const tooltip = screen.getByRole('tooltip', { hidden: true });
        const changes = new MutationObserver(() => {});
        changes.observe(tooltip, { attributeFilter: ['hidden'], childList: true });
        fireEvent.pointerEnter(buttons(rows()[0])[1]);
        expect(changes.takeRecords().map(({ type }) => type)).toEqual(['childList', 'attributes']);
        expect(tooltip.textContent).toBe(texts[0]);
    });

    it('are one popover for the reasons of the disabled actions, which a tap opens', async () => {
        await renderRows(
            withTips,
            texts.map((tooltip) => ({ archive: { disabled: true, tooltip } })),
        );
        for (const [index, row] of rows().entries()) {
            fireEvent.click(buttons(row)[1]);
            expect(await screen.findByText(texts[index], { selector: '[role=dialog]' })).toBeTruthy();
            expect(screen.getAllByRole('dialog')).toHaveLength(1);
        }
    });

    const feature: Action = { name: 'feature', label: 'Feature', requiresConfirmation: false };
    const withMenu = { recordActions: [archive, feature] };
    const menuOf = (row: HTMLElement) => within(row).getByRole('button', { name: /^Open actions for / });
    const press = (element: HTMLElement) => act(async () => void fireEvent.click(element));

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
            act(() => trigger.focus());
            await press(trigger);
            expect(rows().map((row) => menuOf(row).getAttribute('aria-expanded'))).toEqual(
                rows().map((_, at) => String(at === index)),
            );
            expect(within(screen.getByRole('menu')).getByRole('menuitem').textContent).toBe(label);
            await press(screen.getByRole('menuitem'));
            await act(settle);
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
        answer([{ archive: {}, feature: { label: 'Unfeature' } }, { feature: {} }]);
        expect(screen.getByRole('menuitem').textContent).toBe('Unfeature');
    });
});
