import type { FilterValue, Table, TableQuery } from './contract.gen';
import { groupParam } from './table-group';
import { defaultLevels, sortParam } from './table-sort';
import { isBlankText } from './whitespace';

/** A list's query string, by key, as a visit sends it; an `undefined` value sends none. */
export type ListParams = Record<string, FilterValue | number | undefined>;

/** The props of a list's page that change with its query: its records, and what they allow. */
export const RECORD_PROPS = [
    'records',
    'groups',
    'can',
    'recordUrls',
    'recordActions',
    'bulkActions',
    'recordVersions',
    'filterIndicators',
    'searchCapped',
    'summaries',
];

/**
 * The props that a cell's write reloads on a list that scrolls infinitely: those of the written row alone, which the
 * server reads as the redirect's `row` names it and the page matches by route key, and the tabs' counts.
 */
export const ROW_PROPS = [
    'records',
    'can',
    'recordUrls',
    'recordActions',
    'bulkActions',
    'recordVersions',
    'tabCounts',
];

/** The query string's group, which an empty value sends to turn a default group off. */
export const GROUP = 'group';

/** The name under which the inputs' searches hold the list's own, beside each column's that searches on its own. */
export const LIST_SEARCH = '';

// A reorderable table takes only this list's order, its default sort, which the server sends as the query's sort when
// the list asks for none, since the server writes every record's position. A tab narrows the list as a filter does.
export function listsTableOrder(query: TableQuery, table: Pick<Table, 'defaultSort' | 'defaultSortThen'>): boolean {
    const searched = searchValue(query.search) || Object.values(query.searchColumns).some(searchValue);
    const filtered =
        query.tab != null ||
        Object.values(query.filters).some((value) =>
            typeof value === 'string' ? value !== '' : Object.keys(value).length > 0,
        );
    const sort = sortParam(query.sort);
    return !searched && !filtered && !query.group && (!sort || sort === sortParam(defaultLevels(table)));
}

/** The searches as a list's inputs hold them: the list's, under `LIST_SEARCH`, and each column's that searches alone. */
export function querySearches(query: Pick<TableQuery, 'search' | 'searchColumns'>): Record<string, string> {
    return { ...query.searchColumns, [LIST_SEARCH]: query.search ?? '' };
}

function searchValue(value?: string | null) {
    return value && !isBlankText(value) ? value : undefined;
}

/** Whether two sets of searches search the same, a blank search counting as none. */
export function sameSearches(a: Record<string, string>, b: Record<string, string>): boolean {
    return [...new Set([...Object.keys(a), ...Object.keys(b)])].every(
        (name) => searchValue(a[name]) === searchValue(b[name]),
    );
}

/** The query string of `searches`, each column's that is blank sending none. */
export function searchParams(searches: Record<string, string>): ListParams {
    return Object.fromEntries(
        Object.entries(searches).map(([name, value]) => [
            name === LIST_SEARCH ? 'search' : `search_columns[${name}]`,
            searchValue(value),
        ]),
    );
}

/**
 * The query string of a list that `query` describes, with `changes`, filtered by `filters`, on the tab `tab` of a table
 * with tabs. A list whose filters the user cleared sends an empty `filter[]`, as the filters' defaults would filter it
 * otherwise; `defaults` sends none, to filter it by them again.
 */
export function listParams(
    table: Table,
    query: TableQuery,
    tab: string | undefined,
    filters: Record<string, FilterValue>,
    changes: ListParams,
    defaults = false,
): ListParams {
    const cleared =
        !defaults &&
        !Object.keys(filters).length &&
        table.filters.some((filter) => 'default' in filter && filter.default !== undefined);
    const params: ListParams = {
        ...searchParams(querySearches(query)),
        sort: sortParam(query.sort),
        [GROUP]: groupParam(table, query.group),
        page: query.page ?? undefined,
        per_page: query.perPage ?? undefined,
        tab: table.tabs?.length ? tab : undefined,
        ...Object.fromEntries(Object.entries(filters).map(([name, value]) => [`filter[${name}]`, value])),
        ...changes,
    };
    const data = Object.fromEntries(
        Object.entries(params).filter(([name, value]) => value !== undefined && (value !== '' || name === GROUP)),
    );
    return cleared ? { ...data, 'filter[]': '' } : data;
}

/** The address `href` without the query string keys of the table under `namespace`, which a visit then sets. */
export function withoutNamespace(href: string, namespace: string): string {
    const url = new URL(href);
    const kept = new URLSearchParams([...url.searchParams].filter(([key]) => !key.startsWith(`${namespace}[`)));
    const query = kept.toString();
    return query ? `${url.pathname}?${query}` : url.pathname;
}

/** A table's query string keys under `namespace`: `page` is `posts[page]`, and `filter[status]` `posts[filter][status]`. */
export function namespaced(namespace: string, params: ListParams): ListParams {
    return Object.fromEntries(
        Object.entries(params).map(([key, value]) => {
            const bracket = key.indexOf('[');
            const [name, rest] = bracket < 0 ? [key, ''] : [key.slice(0, bracket), key.slice(bracket)];
            return [`${namespace}[${name}]${rest}`, value];
        }),
    );
}
