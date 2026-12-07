// @vitest-environment jsdom
import type { Records, RecordActionsPosition, Resource, ResourceRecord, TableQuery } from '@halogenhq/core';
import { http, router, usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import type { ComponentProps, ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../../crates/halogen/resources/lang/en.json';
import { DataTable } from '@/components/data-table';

// Inertia's infinite scroll needs the app's context, which the table's own tests leave out.
vi.mock('@/components/data-table-scroll', () => ({
    DataTableScroll: ({ children }: { children: ReactNode }) => <div>{children}</div>,
}));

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
            recordActions: [{ type: 'action', name: 'edit', label: 'Edit', isBuiltin: true }],
            toolbarActions: [{ type: 'action', name: 'delete', label: 'Delete selected', isBuiltin: true }],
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
};

function renderTable(
    position?: RecordActionsPosition,
    table: Partial<Resource['table']> = {},
    props: Partial<ComponentProps<typeof DataTable>> = {},
) {
    const keys = Object.fromEntries(data.map((record) => [String(record.id), record]));
    render(
        <DataTable
            resource={resource(position, table)}
            records={records}
            can={Object.fromEntries(Object.keys(keys).map((key) => [key, ['view', 'update']]))}
            recordActions={Object.fromEntries(Object.keys(keys).map((key) => [key, { edit: {} }]))}
            bulkActions={Object.fromEntries(Object.keys(keys).map((key) => [key, ['delete']]))}
            query={query}
            {...props}
        />,
    );
    return screen.queryByRole('table')!;
}

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({
        props: { panel: { path: '/admin', locale: 'en', timezone: 'UTC' }, auth: { user: null }, translations },
    } as unknown as ReturnType<typeof usePage>);
    vi.spyOn(router, 'get').mockImplementation(() => {});
});

afterEach(() => {
    cleanup();
    vi.restoreAllMocks();
});

const t = (key: keyof typeof translations) => translations[key];

describe('the table’s chrome', () => {
    it('tints a selected row and shows a minus on the header checkbox while some rows are selected', () => {
        const table = renderTable();
        const [first, second] = within(table).getAllByRole('row').slice(1);
        expect(first.getAttribute('aria-selected')).toBe('false');

        fireEvent.click(within(first).getByRole('checkbox'));
        expect(first.dataset.state).toBe('selected');
        expect(first.getAttribute('aria-selected')).toBe('true');
        expect(second.dataset.state).toBeUndefined();
        const page = within(table).getByRole('checkbox', { name: t('table.selection.select_page') });
        expect(page.getAttribute('aria-checked')).toBe('mixed');
        expect(page.querySelector('.lucide-minus')).not.toBeNull();
    });

    it('pins the selection, the title and the actions, which come last by default', () => {
        const heads = within(renderTable()).getAllByRole('columnheader');
        expect(heads.map((head) => head.dataset.pinned ?? null)).toEqual(['start', 'start', null, 'end']);
        expect(heads.map((head) => head.dataset.pinEdge ?? null)).toEqual([null, 'start', null, 'end']);
        expect(heads[1].style.insetInlineStart).toBe('var(--pin-start-1, 0px)');
    });

    it('moves the actions before the checkboxes, or between them and the columns', () => {
        const before = within(renderTable('beforeCells')).getAllByRole('columnheader');
        expect(before[0].textContent).toBe(t('table.actions.label'));
        expect(before.map((head) => head.dataset.pinned ?? null)).toEqual(['start', 'start', 'start', null]);
        cleanup();

        const between = within(renderTable('beforeColumns')).getAllByRole('columnheader');
        expect(within(between[0]).queryByRole('checkbox')).not.toBeNull();
        expect(between[1].textContent).toBe(t('table.actions.label'));
    });
});

/** Shows the table as a phone does, below `sm`. */
function onPhone() {
    vi.spyOn(window, 'matchMedia').mockImplementation(
        (media) =>
            ({
                matches: media.includes('width <'),
                media,
                addEventListener: () => {},
                removeEventListener: () => {},
            }) as unknown as MediaQueryList,
    );
}

describe('cards', () => {
    it('lays each record out as a card on a phone, with its labels and values, a sort select and its actions', async () => {
        onPhone();
        renderTable(undefined, {
            columns: [{ ...column('title', 'Title'), sortable: true }, column('status', 'Status')],
        });
        expect(screen.queryByRole('table')).toBeNull();
        const cards = within(await screen.findByRole('list', { name: 'Posts' })).getAllByRole('listitem');
        expect(cards).toHaveLength(2);
        expect(within(cards[0]).getByText('Rust in production')).not.toBeNull();
        expect(within(cards[0]).getByRole('term').textContent).toBe('Status');
        expect(within(cards[0]).getByRole('definition').textContent).toBe('published');
        expect(within(cards[0]).getByRole('checkbox', { name: t('table.selection.select_row') })).not.toBeNull();
        expect(await screen.findByRole('combobox', { name: t('table.sort.label') })).not.toBeNull();
    });

    it('keeps the table on a phone for a table without stacking', () => {
        onPhone();
        renderTable(undefined, { withoutStackedOnMobile: true });
        expect(screen.getByRole('table')).not.toBeNull();
    });

    it('lays a columns layout out in cards at every width, with a collapsible panel', async () => {
        renderTable(undefined, {
            columnsLayout: [
                { type: 'split', components: [{ type: 'column', name: 'title' }], from: 'md' },
                { type: 'panel', components: [{ type: 'column', name: 'status' }], collapsible: true, collapsed: true },
            ],
            contentGrid: { md: 2 },
        });
        const [card] = within(await screen.findByRole('list', { name: 'Posts' })).getAllByRole('listitem');
        const toggle = within(card).getByRole('button', { name: t('table.panel.show') });
        expect(toggle.getAttribute('aria-expanded')).toBe('false');
        fireEvent.click(toggle);
        expect(within(card).getByRole('button', { name: t('table.panel.hide') })).not.toBeNull();
        expect(within(card).getByText('published')).not.toBeNull();
    });
});

describe('table options', () => {
    it('heads the table, groups its columns and tints the rows that the server colors', () => {
        const table = renderTable(undefined, {
            heading: 'Moderation',
            description: 'What waits for a moderator.',
            columnGroups: [{ label: 'Publishing', columns: ['status'] }],
            striped: true,
        });
        expect(screen.getByRole('heading', { name: 'Moderation' })).not.toBeNull();
        expect(screen.getByText('What waits for a moderator.')).not.toBeNull();
        expect(within(table).getByRole('columnheader', { name: 'Publishing' }).getAttribute('colspan')).toBe('1');
        cleanup();

        data[1].$color = 'danger';
        try {
            const rows = within(renderTable()).getAllByRole('row').slice(1);
            expect(rows[1].className).toContain('bg-danger-subtle');
            expect(rows[0].className).not.toContain('bg-danger-subtle');
        } finally {
            delete data[1].$color;
        }
    });

    it('expands a row to its expansion, whose entries load as the list’s optional prop', async () => {
        const request = vi.fn().mockResolvedValue({
            data: JSON.stringify({
                component: 'Halogen/Resources/Index',
                props: { expansion: { values: { body: 'The whole comment' }, urls: {} } },
            }),
        });
        vi.spyOn(http, 'getClient').mockReturnValue({ request } as unknown as ReturnType<typeof http.getClient>);
        const table = renderTable(undefined, {
            expansion: { components: [{ component: 'TextEntry', name: 'body', label: 'Comment' }] },
        } as unknown as Partial<Resource['table']>);
        const toggle = await within(table).findByRole('button', { name: 'Show more of Rust in production' });
        await act(async () => {
            fireEvent.click(toggle);
        });
        expect(toggle.getAttribute('aria-expanded')).toBe('true');
        expect(await screen.findByText('The whole comment')).not.toBeNull();
        expect(request).toHaveBeenCalledWith(
            expect.objectContaining({
                url: '/admin/posts?expand=1',
                headers: expect.objectContaining({ 'X-Inertia-Partial-Data': 'expansion' }),
            }),
        );
    });

    it('selects a row on a click, for a table whose rows select', () => {
        const [first] = within(renderTable(undefined, { recordClick: 'select' }))
            .getAllByRole('row')
            .slice(1);
        fireEvent.click(within(first).getByText('published'));
        expect(first.dataset.state).toBe('selected');
    });

    it('leads a simple resource’s rows to the list’s modal rather than the edit page', () => {
        const table = renderTable(
            undefined,
            {},
            {
                editInModal: { url: (record) => `/admin/posts?edit=${record.id}`, only: ['recordModal'] },
            },
        );
        const [first] = within(table).getAllByRole('row').slice(1);
        expect(within(first).getByRole('link', { name: 'Rust in production' }).getAttribute('href')).toBe(
            '/admin/posts?edit=1',
        );
    });

    it('runs a column’s action from its value, which holds no link', () => {
        const post = vi.spyOn(router, 'post').mockImplementation(() => {});
        const table = renderTable(
            undefined,
            {
                columns: [column('title', 'Title'), { ...column('status', 'Status'), action: 'approve' }],
                recordActions: [{ type: 'action', name: 'approve', label: 'Approve', requiresConfirmation: false }],
            } as unknown as Partial<Resource['table']>,
            { recordActions: { '1': { approve: {} }, '2': {} } },
        );
        const [first, second] = within(table).getAllByRole('row').slice(1);
        fireEvent.click(within(first).getByRole('button', { name: 'published: Approve' }));
        expect(post).toHaveBeenCalledWith('/admin/posts/1/actions/approve', {}, expect.anything());
        expect(within(second).queryByRole('button', { name: /Approve/ })).toBeNull();
    });

    it('offers the actions that the empty state names', async () => {
        const headerActions = [
            { type: 'action', name: 'sync', label: 'Sync partner feed', requiresConfirmation: false },
            { type: 'action', name: 'other', label: 'Other', requiresConfirmation: false },
        ] as unknown as ComponentProps<typeof DataTable>['headerActions'];
        render(
            <DataTable
                resource={resource(undefined, { emptyStateActions: ['sync'] })}
                records={{ ...records, data: [], total: 0, from: null, to: null } as unknown as Records}
                can={{}}
                query={query}
                headerActions={headerActions}
                toolbarStates={{ sync: {}, other: {} }}
            />,
        );
        expect(await screen.findByRole('button', { name: 'Sync partner feed' })).not.toBeNull();
        expect(screen.queryByRole('button', { name: 'Other' })).toBeNull();
    });
});

describe('filters', () => {
    const stage = {
        component: 'SelectFilter',
        name: 'stage',
        label: 'Stage',
        multiple: true,
        options: { pitch: 'Pitch', ready: 'Ready', published: 'Published' },
    };
    const featured = { component: 'TernaryFilter', name: 'featured', label: 'Featured' };

    /** Opens the dropdown of filters once its chunk loads, as the popover's trigger takes the place of the button. */
    async function openFilters() {
        fireEvent.click(await screen.findByRole('button', { name: /^Filters/, expanded: false }));
        return screen.getByRole('dialog', { name: t('table.filters.label') });
    }

    it('heads the dropdown of filters, with a Reset while a filter filters the table', async () => {
        renderTable(
            undefined,
            { filters: [stage, featured], filtersLayout: 'dropdown' } as Partial<Resource['table']>,
            {
                query: { ...query, filters: { stage: ['pitch', 'ready'] } },
            },
        );
        const dialog = await openFilters();
        expect(within(dialog).getByRole('heading', { name: t('table.filters.label') })).not.toBeNull();
        expect(within(dialog).getByRole('combobox', { name: 'Stage' }).textContent).toContain('2 selected');
        fireEvent.click(within(dialog).getByRole('button', { name: t('table.filters.reset') }));
        expect(router.get).toHaveBeenCalled();
    });

    it('lays the filters above the table in the columns that the table sets', async () => {
        renderTable(undefined, { filters: [stage], filtersFormColumns: { sm: 2, lg: 3 } } as Partial<
            Resource['table']
        >);
        const group = await screen.findByRole('group', { name: t('table.filters.label') });
        const grid = within(group).getByRole('combobox', { name: 'Stage' }).closest<HTMLElement>('[style]')!;
        expect(grid.style.getPropertyValue('--grid-columns-lg')).toBe('repeat(3, minmax(0, 1fr))');
        expect(within(group).getByRole('combobox', { name: 'Stage' }).textContent).toContain(t('table.filters.all'));
    });

    const toggle = (name: string, label: string) => ({ component: 'QueryFilter', name, label });

    it('runs one list query for three changes of deferred filters, once Apply counts them', async () => {
        renderTable(undefined, {
            filters: [toggle('mine', 'Mine'), toggle('long', 'Long reads'), toggle('old', 'Old')],
            filtersLayout: 'dropdown',
        } as Partial<Resource['table']>);
        const dialog = await openFilters();
        const apply = within(dialog).getByRole('button', { name: new RegExp(`^${t('table.filters.apply')}`) });
        expect(apply.hasAttribute('disabled')).toBe(true);
        for (const label of ['Mine', 'Long reads', 'Old']) fireEvent.click(within(dialog).getByLabelText(label));
        expect(router.get).not.toHaveBeenCalled();
        expect(apply.textContent).toContain('3');
        fireEvent.click(apply);
        expect(router.get).toHaveBeenCalledTimes(1);
        expect(vi.mocked(router.get).mock.calls[0][1]).toMatchObject({
            'filter[mine]': '1',
            'filter[long]': '1',
            'filter[old]': '1',
        });
    });

    it('applies the filters beside the list as they change, unless the table defers them', async () => {
        renderTable(undefined, { filters: [toggle('mine', 'Mine')], filtersLayout: 'beforeContent' } as Partial<
            Resource['table']
        >);
        expect(screen.getByRole('complementary', { name: t('table.filters.label') })).not.toBeNull();
        fireEvent.click(await screen.findByLabelText('Mine'));
        expect(router.get).toHaveBeenCalledTimes(1);
        cleanup();
        vi.mocked(router.get).mockClear();

        renderTable(undefined, {
            filters: [toggle('mine', 'Mine')],
            filtersLayout: 'beforeContent',
            deferFilters: true,
        } as Partial<Resource['table']>);
        fireEvent.click(await screen.findByLabelText('Mine'));
        expect(router.get).not.toHaveBeenCalled();
        fireEvent.click(screen.getByRole('button', { name: new RegExp(`^${t('table.filters.apply')}`) }));
        expect(router.get).toHaveBeenCalledTimes(1);
    });

    it('shows the filters always on, and the others as the user adds them', async () => {
        renderTable(undefined, {
            filters: [{ ...toggle('mine', 'Mine'), alwaysOn: true }, toggle('old', 'Old')],
            filtersLayout: 'aboveContent',
        } as Partial<Resource['table']>);
        expect(await screen.findByLabelText('Mine')).not.toBeNull();
        expect(screen.queryByLabelText('Old')).toBeNull();
        fireEvent.click(await screen.findByRole('button', { name: t('table.filters.add') }));
        fireEvent.click(await screen.findByRole('menuitem', { name: 'Old' }));
        expect(screen.getByLabelText('Old')).not.toBeNull();
    });

    it('shows a custom filter’s own chips, which clear the field they name', () => {
        renderTable(
            undefined,
            {
                filters: [{ component: 'QueryFilter', name: 'reading_time', label: 'Reading time', form: {} }],
                filtersLayout: 'dropdown',
            } as Partial<Resource['table']>,
            {
                query: { ...query, filters: { reading_time: { min: '5', max: '10' } } },
                filterIndicators: {
                    reading_time: [{ label: 'From 5 min', removable: true, field: 'min' }, { label: 'Up to 10 min' }],
                },
            },
        );
        expect(screen.getByText('Up to 10 min')).not.toBeNull();
        expect(screen.queryByRole('button', { name: 'Remove Up to 10 min' })).toBeNull();
        fireEvent.click(screen.getByRole('button', { name: 'Remove From 5 min' }));
        expect(vi.mocked(router.get).mock.calls[0][1]).toMatchObject({ 'filter[reading_time]': { max: '10' } });
    });

    it('shows no pagination under an empty first page', () => {
        renderTable(
            undefined,
            {},
            {
                records: { ...records, data: [], total: 0, from: null, to: null } as unknown as Records,
            },
        );
        expect(screen.queryByRole('navigation', { name: t('table.pagination.label') })).toBeNull();
    });
});

describe('the table’s query', () => {
    const sortable = [
        { ...column('title', 'Title'), sortable: true },
        { ...column('status', 'Status'), sortable: true },
    ];
    /** The query string of the table's last visit. */
    const visited = () => vi.mocked(router.get).mock.lastCall?.[1] as Record<string, unknown>;

    it('sorts by a header, and adds the next level with a shift-click, numbering each', () => {
        const table = renderTable(undefined, { columns: sortable } as Partial<Resource['table']>, {
            query: { ...query, sort: [{ name: 'title', descending: true }] },
        });
        fireEvent.click(within(table).getByRole('button', { name: /^Status/ }), { shiftKey: true });
        expect(visited().sort).toBe('-title,status');
        fireEvent.click(within(table).getByRole('button', { name: /^Status/ }));
        expect(visited().sort).toBe('status');
        cleanup();

        const sorted = renderTable(undefined, { columns: sortable } as Partial<Resource['table']>, {
            query: {
                ...query,
                sort: [
                    { name: 'status', descending: false },
                    { name: 'title', descending: true },
                ],
            },
        });
        const [title, status] = within(sorted).getAllByRole('columnheader').slice(1, 3);
        expect(status.getAttribute('aria-sort')).toBe('ascending');
        expect(title.getAttribute('aria-sort')).toBe('none');
        expect(within(title).getByRole('button').textContent).toBe('Title2');
    });

    it('runs the rows of a grouped page under their groups’ rows, which collapse them', async () => {
        const table = renderTable(
            undefined,
            { groups: [{ name: 'status', label: 'Status', collapsible: true }] } as Partial<Resource['table']>,
            {
                query: { ...query, group: { name: 'status', descending: false } },
                groups: [
                    { key: 'published', title: 'Published', start: 0, count: 1 },
                    { key: 'draft', title: 'Draft', start: 1, count: 1 },
                ],
            },
        );
        const draft = await within(table).findByRole('button', { name: 'Draft' });
        expect(
            within(table)
                .getAllByRole('row')
                .map((row) => row.textContent),
        ).toEqual([
            expect.anything(),
            'Published',
            expect.stringContaining('Rust in production'),
            'Draft',
            expect.stringContaining('Draft: async traits'),
        ]);
        expect(draft.getAttribute('aria-expanded')).toBe('true');
        fireEvent.click(draft);
        expect(draft.getAttribute('aria-expanded')).toBe('false');
        expect(within(table).queryByText('Draft: async traits')).toBeNull();
        expect(within(table).getByText('Rust in production')).not.toBeNull();
    });

    it('groups by nothing with an empty group, which turns a default group off', async () => {
        renderTable(
            undefined,
            {
                groups: [{ name: 'status', label: 'Status' }],
                defaultGroup: { column: 'status', descending: false },
            } as Partial<Resource['table']>,
            { query: { ...query, group: { name: 'status', descending: false } } },
        );
        fireEvent.click(await screen.findByRole('combobox', { name: t('table.group.label') }));
        fireEvent.click(screen.getByRole('option', { name: t('table.group.none') }));
        expect(visited().group).toBe('');
    });

    it('names the searched columns, and searches a column on its own once the input is still', async () => {
        vi.useFakeTimers();
        try {
            renderTable(
                undefined,
                {
                    searchable: true,
                    searchLabels: ['Title', 'Status'],
                    searchDebounce: 200,
                    columns: [
                        column('title', 'Title'),
                        { ...column('status', 'Status'), searchableIndividually: true },
                    ],
                } as Partial<Resource['table']>,
                { query: { ...query, search: 'rust' } },
            );
            expect(screen.getByRole('textbox', { name: t('table.search') }).getAttribute('placeholder')).toBe(
                'Search Title or Status',
            );
            fireEvent.input(screen.getByRole('textbox', { name: 'Search Status' }), { target: { value: 'draft' } });
            await act(async () => {
                vi.advanceTimersByTime(200);
            });
            expect(visited()).toMatchObject({ search: 'rust', 'search_columns[status]': 'draft' });
        } finally {
            vi.useRealTimers();
        }
    });

    it('searches as the input loses the focus, for a table that waits for it', () => {
        renderTable(undefined, { searchable: true, searchOnBlur: true } as Partial<Resource['table']>);
        const input = screen.getByRole('textbox', { name: t('table.search') });
        fireEvent.input(input, { target: { value: 'async' } });
        expect(router.get).not.toHaveBeenCalled();
        fireEvent.focusOut(input);
        expect(visited().search).toBe('async');
    });
});

describe('pages and selection', () => {
    const visited = () => vi.mocked(router.get).mock.lastCall?.[1] as Record<string, unknown>;
    const pager = () => screen.getByRole('navigation', { name: t('table.pagination.label') });
    const link = (page: number | null) => ({ url: null, label: page ? String(page) : '...', page, active: page === 3 });

    it('leads to the first and the last pages, and to a typed page when the links leave pages out', () => {
        renderTable(
            undefined,
            { extremePaginationLinks: true },
            {
                records: {
                    ...records,
                    current_page: 3,
                    last_page: 9,
                    total: 90,
                    links: [link(null), link(1), link(2), link(3), link(4), link(null), link(9), link(null)],
                } as unknown as Records,
            },
        );
        fireEvent.click(within(pager()).getByRole('button', { name: t('table.pagination.last') }));
        expect(visited().page).toBe(9);
        fireEvent.click(within(pager()).getByRole('button', { name: t('table.pagination.first') }));
        expect(visited().page).toBe(1);
        const jump = within(pager()).getByRole('spinbutton', { name: t('table.pagination.jump') });
        fireEvent.input(jump, { target: { value: '12' } });
        fireEvent.keyDown(jump, { key: 'Enter' });
        expect(visited().page).toBe(1);
        fireEvent.input(jump, { target: { value: '6' } });
        fireEvent.keyDown(jump, { key: 'Enter' });
        expect(visited().page).toBe(6);
    });

    it('shows one page without a pager for a table without pagination', () => {
        renderTable(
            undefined,
            { withoutPagination: true, paginationPageOptions: [1000] },
            {
                records: {
                    data,
                    current_page: 1,
                    per_page: 1000,
                    from: 1,
                    to: 2,
                    next_page_url: null,
                    prev_page_url: null,
                } as unknown as Records,
            },
        );
        expect(screen.queryByRole('navigation', { name: t('table.pagination.label') })).toBeNull();
        expect(screen.getByText('Showing 1 to 2')).toBeTruthy();
    });

    it('selects the rows between the last one clicked and a shift-clicked one', () => {
        const three = [...data, { id: 3, title: 'Zero-cost futures', status: 'draft' }];
        const keys = three.map((record) => String(record.id));
        render(
            <DataTable
                resource={resource()}
                records={{ ...records, data: three, total: 3, to: 3 } as unknown as Records}
                can={Object.fromEntries(keys.map((key) => [key, ['view']]))}
                bulkActions={Object.fromEntries(keys.map((key) => [key, ['delete']]))}
                query={query}
            />,
        );
        const rows = within(screen.getByRole('table')).getAllByRole('row').slice(1);
        fireEvent.click(within(rows[0]).getByRole('checkbox'));
        fireEvent.click(within(rows[2]).getByRole('checkbox'), { shiftKey: true });
        expect(rows.map((row) => row.dataset.state)).toEqual(['selected', 'selected', 'selected']);
        fireEvent.click(within(rows[1]).getByRole('checkbox'));
        fireEvent.click(within(rows[0]).getByRole('checkbox'), { shiftKey: true });
        expect(rows.map((row) => row.dataset.state)).toEqual([undefined, undefined, 'selected']);
    });

    it('counts every matching record but the rows deselected after selecting them all', async () => {
        const table = renderTable(
            undefined,
            { maxSelectableRecords: 1000 },
            { records: { ...records, total: 40, last_page: 4 } as unknown as Records },
        );
        fireEvent.click(within(table).getAllByRole('checkbox')[0]);
        fireEvent.click(await screen.findByRole('button', { name: 'Select all 40 posts matching' }));
        expect(screen.getByRole('status').textContent).toBe('All 40 posts matching are selected.');
        fireEvent.click(within(within(table).getAllByRole('row')[1]).getByRole('checkbox'));
        expect(screen.getByRole('status').textContent).toBe('39 of 40 posts matching are selected.');
    });

    it('lets the viewer pause the polling, which the browser keeps', async () => {
        renderTable(undefined, { pollingInterval: 30_000, pollingToggle: true });
        fireEvent.click(await screen.findByRole('button', { name: t('table.polling.pause') }));
        expect(localStorage.getItem('halogen:polling:guest:/admin/posts')).toBe('paused');
        cleanup();

        renderTable(undefined, { pollingInterval: 30_000, pollingToggle: true });
        fireEvent.click(await screen.findByRole('button', { name: t('table.polling.resume') }));
        expect(localStorage.getItem('halogen:polling:guest:/admin/posts')).toBeNull();
    });

    it('keeps the focus in a row of a list that scrolls infinitely as the rest of its code loads', async () => {
        const table = renderTable(undefined, { infiniteScroll: true });
        const row = within(table).getAllByRole('row')[1];
        row.focus();
        await act(() => vi.dynamicImportSettled());
        expect(document.activeElement).toBe(row);
        expect(row.isConnected).toBe(true);
    });

    it('sorts a client-side table in the browser, showing the sort in the address alone', async () => {
        const replace = vi.spyOn(router, 'replace').mockImplementation(() => {});
        renderTable(undefined, {
            clientSide: true,
            withoutPagination: true,
            columns: [{ ...column('title', 'Title'), sortable: true }],
        } as Partial<Resource['table']>);
        // The table sorts on the server until the features that sort in the browser have loaded.
        await act(() => vi.dynamicImportSettled());
        fireEvent.click(within(screen.getByRole('table')).getByRole('button', { name: /^Title/ }));
        expect(router.get).not.toHaveBeenCalled();
        expect(replace.mock.lastCall?.[0].url).toContain('sort=title');
    });
});
