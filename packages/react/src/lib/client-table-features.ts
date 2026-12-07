import type { Column, TableQuery } from '@halogenhq/core';
import { mergeDataIntoQueryString, type RequestPayload } from '@inertiajs/core';
import { router } from '@inertiajs/react';
import {
    columnFilteringFeature,
    createFilteredRowModel,
    createSortedRowModel,
    filterFn_includesString,
    globalFilteringFeature,
    sortFn_text,
    tableFeatures,
} from '@tanstack/react-table';
import { listFeatures, type ClientTable, type ListFeatures } from '@/lib/table-features';

/**
 * The TanStack features of a client-side table: those of every list, with the row models that sort its records and
 * search them in the browser.
 */
const features = tableFeatures({
    ...listFeatures,
    columnFilteringFeature,
    globalFilteringFeature,
    sortedRowModel: createSortedRowModel(),
    filteredRowModel: createFilteredRowModel(),
    // Text sorts without case, and every other value as it compares, which ISO 8601 dates and times do in time order.
    sortFns: { text: sortFn_text },
    filterFns: { includesString: filterFn_includesString },
});

/**
 * What a client-side table, `clientSide` in its schema, adds to every list's table, in a chunk of its own: its
 * features, and the options and state that search its searchable columns for the query's search and each column's.
 */
export const clientTable: ClientTable = {
    // A superset of every list's features, which the columns and the options of every list fit.
    features: features as unknown as ListFeatures,
    table: (columns: Column[], query: TableQuery) => {
        const searchable = new Set(columns.filter((column) => column.searchable).map((column) => column.name));
        return {
            options: {
                globalFilterFn: 'includesString',
                getColumnCanGlobalFilter: (column: { id: string }) => searchable.has(column.id),
            },
            state: {
                globalFilter: query.search ?? '',
                columnFilters: Object.entries(query.searchColumns).map(([id, value]) => ({ id, value })),
            },
        };
    },
    show: (base, params, next) => {
        const [url] = mergeDataIntoQueryString('get', base, params as RequestPayload);
        router.replace({
            url,
            preserveState: true,
            preserveScroll: true,
            props: (current) => ({ ...current, query: { ...(current.query as TableQuery), ...next } }),
        });
    },
};
