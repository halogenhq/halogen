import type { FilterValue, ListLayout, Table, TableQuery } from './contract.gen';
import { sameJson } from './json';
import { RECORD_PROPS } from './record-props';
import { groupParam } from './table-group';
import { defaultLevels, sortParam } from './table-sort';
import { resolveUrl } from './url';
import { isBlankText } from './whitespace';

// An `undefined` value sends none.
export type ListParams = Record<string, FilterValue | number | undefined>;

// What a reload of the list under the same query brings, as after a write or a poll.
export const LIST_PROPS = [...RECORD_PROPS, 'tabCounts', 'actionBadges', 'allSummaries'];

// What a cell's write reloads on a list that scrolls infinitely: the written row alone, which the server reads as the
// redirect's `row` names it and the page matches by route key, with the counts of the tabs and of the header's actions.
export const ROW_PROPS = [
    'records',
    'can',
    'recordUrls',
    'recordActions',
    'bulkActions',
    'recordVersions',
    'recordIconNodes',
    'tabCounts',
    'actionBadges',
];

// An empty value turns a default group off.
export const GROUP = 'group';

// Holds the list's own search, beside each column's that searches on its own.
export const LIST_SEARCH = '';

// A reorderable table takes only this list's order, its default sort, which the server sends as the query's sort when
// the list asks for none, since the server writes every record's position. A tab narrows the list as a filter does.
export function listsTableOrder(query: TableQuery, table: Pick<Table, 'defaultSort' | 'defaultSortThen'>): boolean {
    const filtered =
        query.tab != null ||
        Object.values(query.filters).some((value) =>
            typeof value === 'string' ? value !== '' : Object.keys(value).length > 0,
        );
    const sort = sortParam(query.sort);
    return !isSearched(query) && !filtered && !query.group && (!sort || sort === sortParam(defaultLevels(table)));
}

// Whether the user looks for some of the records. The filters at their defaults narrow no list: it opens with them, and
// clearing the search and the filters goes back to them.
export function isNarrowed(query: TableQuery, table: Pick<Table, 'filters'>): boolean {
    return (
        isSearched(query) ||
        Object.entries(query.filters).some(([name, value]) => {
            const filter = table.filters.find((filter) => filter.name === name);
            return !(filter && 'default' in filter && sameJson(filter.default, value));
        })
    );
}

function isSearched(query: TableQuery) {
    return !!searchValue(query.search) || Object.values(query.searchColumns).some(searchValue);
}

export function querySearches(query: Pick<TableQuery, 'search' | 'searchColumns'>): Record<string, string> {
    return { ...query.searchColumns, [LIST_SEARCH]: query.search ?? '' };
}

function searchValue(value?: string | null) {
    return value && !isBlankText(value) ? value : undefined;
}

// A blank search counts as none.
export function sameSearches(a: Record<string, string>, b: Record<string, string>): boolean {
    return [...new Set([...Object.keys(a), ...Object.keys(b)])].every(
        (name) => searchValue(a[name]) === searchValue(b[name]),
    );
}

// A column's blank search sends none.
export function searchParams(searches: Record<string, string>): ListParams {
    return Object.fromEntries(
        Object.entries(searches).map(([name, value]) => [
            name === LIST_SEARCH ? 'search' : `search_columns[${name}]`,
            searchValue(value),
        ]),
    );
}

// A list whose filters the user cleared sends an empty `filter[]`, as the filters' defaults would filter it otherwise.
// `defaults` sends none, to filter it by them again.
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
        // A layout groups the records itself, and leaves the table's group for the rows.
        ...(query.layout ? {} : { [GROUP]: groupParam(table, query.group) }),
        layout: query.layout,
        ...Object.fromEntries(Object.entries(query.limits ?? {}).map(([key, limit]) => [`limits[${key}]`, limit])),
        calendar: query.calendar,
        planner: query.planner,
        date: query.date,
        page: query.page ?? undefined,
        per_page: query.perPage ?? undefined,
        tab: table.tabs?.length ? tab : undefined,
        locale: table.locales ? query.locale : undefined,
        ...Object.fromEntries(Object.entries(filters).map(([name, value]) => [`filter[${name}]`, value])),
        ...changes,
    };
    const data = Object.fromEntries(
        Object.entries(params).filter(([name, value]) => value !== undefined && (value !== '' || name === GROUP)),
    );
    return cleared ? { ...data, 'filter[]': '' } : data;
}

// Where a layout stands, which another layout leaves behind: how far each column of a board loaded, or the view and the
// date of a calendar or a planner.
export function withoutPlace(query: TableQuery): ListParams {
    return { ...withoutLimits(query), calendar: undefined, planner: undefined, date: undefined };
}

// A calendar and a planner have an order of their own, and show no column.
export function showsDays(layout: ListLayout | null | undefined): boolean {
    return layout === 'calendar' || layout === 'planner';
}

// The list's query without the view that the server named for its calendar or its planner, which the address holds only
// when the user chose it. The address of an embedded planner is the page's, so its view stays.
export function chosenQuery(query: TableQuery, url: string, embedded: boolean): TableQuery {
    const { searchParams } = resolveUrl(url);
    const calendar = searchParams.has('calendar') ? query.calendar : undefined;
    const planner = embedded || searchParams.has('planner') ? query.planner : undefined;
    return calendar === query.calendar && planner === query.planner ? query : { ...query, calendar, planner };
}

// The pages of a board's records also leave behind how far its columns loaded.
export function withoutLimits(query: TableQuery): ListParams {
    return Object.fromEntries(Object.keys(query.limits ?? {}).map((key) => [`limits[${key}]`, undefined]));
}

export function withoutNamespace(href: string, namespace: string): string {
    const url = new URL(href);
    const kept = new URLSearchParams([...url.searchParams].filter(([key]) => !key.startsWith(`${namespace}[`)));
    const query = kept.toString();
    return query ? `${url.pathname}?${query}` : url.pathname;
}

// `page` is `posts[page]`, and `filter[status]` `posts[filter][status]`.
export function namespaced(namespace: string, params: ListParams): ListParams {
    return Object.fromEntries(
        Object.entries(params).map(([key, value]) => {
            const bracket = key.indexOf('[');
            const [name, rest] = bracket < 0 ? [key, ''] : [key.slice(0, bracket), key.slice(bracket)];
            return [`${namespace}[${name}]${rest}`, value];
        }),
    );
}
