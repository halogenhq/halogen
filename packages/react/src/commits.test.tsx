// @vitest-environment jsdom
// What one change costs React: a letter typed in a form, a row selected in a list, and a response that brings the list
// none of its own props. The panel ships React's production build, whose `<Profiler>` is off, so the counts are taken
// here rather than in the browser's trace. A limit goes down with the work that lowers its count, and never up.
import type { Records, Resource, TableQuery } from '@halogenhq/core';
import type { Page } from '@inertiajs/core';
import { App, router, usePage } from '@inertiajs/react';
import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { Profiler, type ReactNode } from 'react';
import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import translations from '@halogenhq/core/lang/en.json';
import { ResourceForm } from '@/components/form/resource-form';
import { DataTable } from '@/components/table/data-table';

const counts = vi.hoisted(() => ({ commits: 0, cells: 0, fields: 0 }));

// `onRender` runs once for each commit that draws anything under its `<Profiler>`, a reader of a context among it.
vi.mock('@/components/columns/column-cell', async (original) => {
    const actual = await original<typeof import('@/components/columns/column-cell')>();
    const { createElement, Profiler } = await import('react');
    const onRender = () => counts.cells++;
    return {
        ...actual,
        ColumnCell: (props: Parameters<typeof actual.ColumnCell>[0]) =>
            createElement(Profiler, { id: 'cell', onRender }, createElement(actual.ColumnCell, props)),
    };
});
vi.mock('@/components/fields/text-input', async (original) => {
    const actual = await original<typeof import('@/components/fields/text-input')>();
    const { createElement, Profiler } = await import('react');
    const onRender = () => counts.fields++;
    return {
        ...actual,
        TextInputField: (props: Parameters<typeof actual.TextInputField>[0]) =>
            createElement(Profiler, { id: 'field', onRender }, createElement(actual.TextInputField, props)),
    };
});

// Inertia's own `usePage`, which a test that renders no `<App>` gives a page.
vi.mock('@inertiajs/react', async (original) => {
    const actual = await original<typeof import('@inertiajs/react')>();
    return { ...actual, usePage: vi.fn(actual.usePage) };
});

const props = {
    panel: { path: '/admin', locale: 'en', formattingLocale: 'en', timezone: 'UTC' },
    auth: { user: null },
    translations,
};

const FIELDS = ['title', 'slug', 'teaser'];
const ROWS = [1, 2, 3, 4, 5];
const CELLS = ROWS.length * 2;

const form = {
    slug: 'posts',
    modelLabel: 'post',
    recordRouteKeyName: 'id',
    recordTitleAttribute: 'title',
    form: { columns: {}, components: FIELDS.map((name) => ({ component: 'TextInput', name, label: name })) },
    table: {},
} as unknown as Resource;

const column = (name: string) => ({
    component: 'TextColumn',
    name,
    label: name,
    sortable: false,
    searchable: false,
    toggleable: false,
});

const list = {
    version: 1,
    slug: 'posts',
    modelLabel: 'post',
    pluralModelLabel: 'posts',
    navigationLabel: 'Posts',
    recordRouteKeyName: 'id',
    recordTitleAttribute: 'title',
    table: {
        columns: [column('title'), column('stage')],
        filters: [],
        filtersLayout: 'dropdown',
        recordActions: [],
        toolbarActions: [{ type: 'action', name: 'delete', label: 'Delete selected', isBuiltin: true }],
        headerActions: [],
        paginationPageOptions: [10],
        defaultPaginationPageOption: 10,
    },
} as unknown as Resource;

const records = {
    data: ROWS.map((id) => ({ id, title: `Post ${id}`, stage: 'draft' })),
    current_page: 1,
    last_page: 1,
    per_page: 10,
    total: ROWS.length,
    from: 1,
    to: ROWS.length,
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

const byRow = <T,>(value: T) => Object.fromEntries(ROWS.map((id) => [String(id), value]));
const can = byRow(['view', 'update', 'delete']);
const bulkActions = byRow(['delete']);

const List = () => <DataTable resource={list} records={records} can={can} bulkActions={bulkActions} query={query} />;

const profiled = (children: ReactNode) => (
    <Profiler id="page" onRender={() => counts.commits++}>
        {children}
    </Profiler>
);

async function count(change: () => unknown) {
    Object.assign(counts, { commits: 0, cells: 0, fields: 0 });
    await act(async () => void (await change()));
    return { ...counts };
}

beforeEach(() => {
    vi.mocked(usePage).mockReturnValue({ url: '/admin/posts', props } as unknown as ReturnType<typeof usePage>);
});

afterEach(() => {
    cleanup();
    vi.mocked(usePage).mockReset();
});

it('draws a form twice at most as a letter is typed', async ({ annotate }) => {
    render(profiled(<ResourceForm resource={form} record={{ id: 1, title: 'Spring' }} />));
    const title = await screen.findByRole('textbox', { name: 'title' });
    const type = (value: string) => fireEvent.input(title, { target: { value } });
    // The first letter also shows the form's unsaved changes.
    await act(async () => void type('Spring i'));

    const { commits, fields } = await count(() => type('Spring is'));
    await annotate(`A letter typed: ${commits} commits, ${fields} draws of ${FIELDS.length} fields`);
    expect(fields).toBeGreaterThan(0);
    expect(commits).toBeLessThanOrEqual(2);
    expect(fields).toBeLessThanOrEqual(FIELDS.length * 2);
});

it('draws each cell of a list once at most as a row is selected', async ({ annotate }) => {
    render(profiled(<List />));
    const rows = screen.getAllByRole('checkbox', { name: translations['table.selection.select_row'] });
    // The first selection loads the bar of the selection's actions.
    fireEvent.click(rows[0]);
    await screen.findByRole('button', { name: 'Delete selected' });

    const { commits, cells } = await count(() => fireEvent.click(rows[1]));
    await annotate(`A row selected: ${commits} commits, ${cells} draws of ${CELLS} cells`);
    expect(commits).toBeGreaterThan(0);
    expect(commits).toBeLessThanOrEqual(2);
    expect(cells).toBeLessThanOrEqual(CELLS);
});

it("draws each cell of a list once at most as the navigation's badges arrive", async ({ annotate }) => {
    vi.mocked(usePage).mockReset();
    const page = { component: 'List', url: '/admin/posts', version: null, props } as unknown as Page;
    render(profiled(<App initialPage={page} initialComponent={List} resolveComponent={() => List} />));
    await screen.findByText('Post 1');

    const badges = { '/admin/comments': { label: '3' } };
    const { commits, cells } = await count(
        () =>
            new Promise<void>((resolve) =>
                router.replaceProp('navigationBadges', badges, { onFinish: () => resolve() }),
            ),
    );
    await annotate(`A badge response: ${commits} commits, ${cells} draws of ${CELLS} cells`);
    expect(commits).toBeGreaterThan(0);
    expect(commits).toBeLessThanOrEqual(2);
    expect(cells).toBeLessThanOrEqual(CELLS);
});
