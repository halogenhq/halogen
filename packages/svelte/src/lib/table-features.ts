import type { Column, Records, ResourceRecord, TableQuery } from '@halogenhq/core';
import {
    columnOrderingFeature,
    columnPinningFeature,
    columnSizingFeature,
    columnVisibilityFeature,
    rowSortingFeature,
    tableFeatures,
} from '@tanstack/svelte-table';
import type { FooterSummaries } from '@/components/table/data-table-summary/summaries';

// The server sorts, searches and pages the records.
export const listFeatures = tableFeatures({
    rowSortingFeature,
    columnVisibilityFeature,
    columnOrderingFeature,
    columnPinningFeature,
    columnSizingFeature,
});

export type ListFeatures = typeof listFeatures;

// What a client-side table's chunk adds, which sorts and searches the records in the browser.
export type ClientTable = {
    features: ListFeatures;
    options: (columns: () => Column[]) => object;
    state: (query: TableQuery) => object;
    // The footer's summaries of `held`, the records that the search in the browser leaves, null without any.
    summaries: (columns: Column[], records: Records, held: ResourceRecord[]) => FooterSummaries | null;
};
