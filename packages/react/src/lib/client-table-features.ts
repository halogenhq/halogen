import { foldSearch, type Column, type TableQuery } from '@halogenhq/core';
import { summarizeRecords } from '@halogenhq/core/record-summaries';
import { summarizers } from '@halogenhq/core/table';
import {
    columnFilteringFeature,
    constructFilterFn,
    createFilteredRowModel,
    createSortedRowModel,
    globalFilteringFeature,
    sortFn_text,
    tableFeatures,
} from '@tanstack/react-table';
import { listFeatures, type ClientTable, type ListFeatures } from '@/lib/table-features';

// TanStack's `includesString` over text folded as the server's search folds it, whatever its case and accents.
const includesFolded = constructFilterFn({
    filter: (dataValue: string | undefined, filterValue: string) => Boolean(dataValue?.includes(filterValue)),
    autoRemove: (value: unknown) => !value,
    resolveFilterValue: (value: unknown) => foldSearch(String(value)),
    resolveDataValue: (value: unknown) => (value == null ? undefined : foldSearch(String(value))),
});

// Every list's features, with the row models that sort and search the records in the browser.
const features = tableFeatures({
    ...listFeatures,
    columnFilteringFeature,
    globalFilteringFeature,
    sortedRowModel: createSortedRowModel(),
    filteredRowModel: createFilteredRowModel(),
    // Text sorts without case, and every other value as it compares, which ISO 8601 dates and times do in time order.
    sortFns: { text: sortFn_text },
    filterFns: { includesString: includesFolded },
});

// A chunk of its own, for a table that is `clientSide` in its schema.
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
    // The server sums up none of the records that the browser searches. A list that holds every match sums up all of
    // them, and one of several batches its own records alone.
    summaries: (columns, records, held) => {
        if (!columns.some((column) => summarizers(column).length > 0)) return null;
        const summed = summarizeRecords(columns, held);
        return records.next_page_url || records.prev_page_url ? { page: summed, all: null } : { all: summed };
    },
};
