// @vitest-environment jsdom
import type { Records, RecordActionsPosition, Resource, ResourceRecord, TableQuery } from '@halogenhq/core';
import { router, usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen, within } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import translations from '../../../../crates/halogen/resources/lang/en.json';
import { DataTable } from '@/components/data-table';

const column = (name: string, label: string) => ({
    component: 'TextColumn',
    name,
    label,
    sortable: false,
    searchable: false,
    toggleable: false,
});

function resource(position?: RecordActionsPosition): Resource {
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
    sort: null,
    descending: false,
    page: 1,
    cursor: null,
    perPage: 10,
    filters: {},
};

function renderTable(position?: RecordActionsPosition) {
    const keys = Object.fromEntries(data.map((record) => [String(record.id), record]));
    render(
        <DataTable
            resource={resource(position)}
            records={records}
            can={Object.fromEntries(Object.keys(keys).map((key) => [key, ['view', 'update']]))}
            recordActions={Object.fromEntries(Object.keys(keys).map((key) => [key, { edit: {} }]))}
            bulkActions={Object.fromEntries(Object.keys(keys).map((key) => [key, ['delete']]))}
            query={query}
        />,
    );
    return screen.getByRole('table');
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
