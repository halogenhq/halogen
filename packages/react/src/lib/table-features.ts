import type { Column, TableQuery } from '@halogenhq/core';
import type { ListParams } from '@halogenhq/core/table';
import {
    columnOrderingFeature,
    columnPinningFeature,
    columnSizingFeature,
    columnVisibilityFeature,
    rowSelectionFeature,
    rowSortingFeature,
    tableFeatures,
} from '@tanstack/react-table';

// The server sorts, searches and pages the records.
export const listFeatures = tableFeatures({
    rowSortingFeature,
    rowSelectionFeature,
    columnVisibilityFeature,
    columnOrderingFeature,
    columnPinningFeature,
    columnSizingFeature,
});

export type ListFeatures = typeof listFeatures;

// What a client-side table's chunk adds, which sorts and searches the records in the browser.
export type ClientTable = {
    features: ListFeatures;
    table: (columns: Column[], query: TableQuery) => { options: object; state: object };
    // Updates the list's URL and query prop without requesting records from the server.
    sort: (base: string, params: ListParams, sort: string | undefined) => void;
    search: (base: string, params: ListParams, searches: Record<string, string>) => void;
};
