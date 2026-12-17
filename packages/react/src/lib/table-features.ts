import type { Column, TableQuery } from '@halogenhq/core';
import {
    columnOrderingFeature,
    columnPinningFeature,
    columnSizingFeature,
    columnVisibilityFeature,
    rowSortingFeature,
    tableFeatures,
} from '@tanstack/react-table';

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
    table: (columns: Column[], query: TableQuery) => { options: object; state: object };
};
