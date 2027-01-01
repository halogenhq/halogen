import type { Action, BulkSelection, RecordVersions, TableQuery } from './contract.gen';
import { filterParams } from './filters';
import type { SelectionSnapshot } from './table-selection';

// The endpoint that a bulk action of the list at `base` runs at. With every matching record selected, the searches, the
// filters, the tab and the layout of its query string pick the records. A list without a filter says so, since the
// server filters a query that names none by the defaults.
export function bulkActionUrl(base: string, action: Action, query: TableQuery, allMatching: boolean): string {
    const url = `${base}/bulk-actions/${encodeURIComponent(action.name)}`;
    if (!allMatching) return url;
    const params = new URLSearchParams();
    if (query.search) params.set('search', query.search);
    if (query.tab) params.set('tab', query.tab);
    for (const [name, value] of Object.entries(query.searchColumns)) params.set(`search_columns[${name}]`, value);
    const filters = Object.entries(query.filters);
    if (!filters.length) params.set('filter[]', '');
    for (const [name, value] of filters)
        for (const [key, item] of filterParams(`filter[${name}]`, value)) params.append(key, item);
    if (query.layout) params.set('layout', query.layout);
    if (query.calendar) params.set('calendar', query.calendar);
    if (query.planner) params.set('planner', query.planner);
    if (query.date) params.set('date', query.date);
    return `${url}?${params}`;
}

// The records that a bulk action's run posts, with the `versions` that the selected rows showed for an action that
// requires them, so that the server rejects a record changed since.
export function bulkSelection(
    { keys, allMatching, except }: SelectionSnapshot,
    versions?: RecordVersions,
): BulkSelection {
    if (allMatching) return { all: true, except };
    return { keys: [...keys], ...(versions && { versions }) };
}

// Whether a run on the selection takes the record of `key`.
export function isInSelection({ keys, allMatching, except }: SelectionSnapshot, key: string): boolean {
    return allMatching ? !except.includes(key) : keys.has(key);
}
