import type { Resource, ResourceRecord } from '@halogenhq/core';
import { screen } from '@testing-library/dom';

// The resource whose list the list's and the action's suites show, under `/admin/posts`, with no query, filter or
// action of its own.
export const posts: Resource = {
    v: 1,
    slug: 'posts',
    modelLabel: 'post',
    pluralModelLabel: 'posts',
    navigationLabel: 'Posts',
    recordRouteKeyName: 'id',
    recordTitleAttribute: 'title',
    form: { columns: { default: 1 }, components: [] },
    table: {
        columns: [
            {
                component: 'TextColumn',
                name: 'title',
                label: 'Title',
                sortable: true,
                searchable: true,
                toggleable: false,
            },
            {
                component: 'TextColumn',
                name: 'status',
                label: 'Status',
                sortable: true,
                searchable: false,
                toggleable: false,
            },
        ],
        filters: [],
        filtersLayout: 'dropdown',
        filtersFormColumns: { default: 1, md: 2 },
        filtersFormWidth: 'sm',
        recordActions: [],
        toolbarActions: [],
        headerActions: [],
        paginationPageOptions: [10],
        defaultPaginationPageOption: 10,
        maxSelectableRecords: 1000,
    },
};

export const records: ResourceRecord[] = [
    { id: 1, title: 'Rust in production', status: 'published' },
    { id: 2, title: 'Async traits', status: 'draft' },
    { id: 3, title: 'Zero-cost futures', status: 'draft' },
];

export function row(title: string): Promise<HTMLElement> {
    return screen.findByRole('row', { name: new RegExp(title) }, { timeout: 5000 });
}
