import type { Filter, Icon, NavigationGroup, Paginator, Records, Resource, TableQuery } from './contract.gen';
import { capitalized, type Translator } from './i18n';
import { activeItem } from './navigation';
import { shownTab } from './list-session';
import { isNarrowed } from './table-query';

// Whether the list shows no record and nothing that the reader chose may leave one out, such as a search, a filter, a tab
// other than its first, a lens or a view. Its tools have nothing to work on. A board, a calendar or a planner has its own.
export function isBareList(
    { lens, table }: Pick<Resource, 'lens' | 'table'>,
    records?: Records | null,
    query?: TableQuery | null,
): boolean {
    if (!records || !query || records.data.length > 0) return false;
    const isFirstPage = !((records as Paginator).current_page > 1) && !query.cursor;
    return (
        isFirstPage &&
        !lens &&
        !query.layout &&
        shownTab(table, query) === shownTab(table, { ...query, tab: null }) &&
        Object.keys(query.filters).length === 0 &&
        !isNarrowed(query, table)
    );
}

// Whether the resource has no record yet, as far as the page knows without asking the server: another tab or the trash
// may hold some.
export function isBlankList(
    resource: Pick<Resource, 'lens' | 'table'>,
    records?: Records | null,
    query?: TableQuery | null,
): boolean {
    const { tabs, filters } = resource.table;
    return isBareList(resource, records, query) && !tabs?.length && !filters.some(isTrash);
}

const isTrash = (filter: Filter) => filter.component === 'TrashedFilter';

// Whether the New button stands in the empty state rather than in the page's header, unless the host draws that itself.
export function emptyStateCreates(
    resource: Pick<Resource, 'lens' | 'table'>,
    records?: Records | null,
    query?: TableQuery | null,
): boolean {
    return !resource.table.emptyStateComponent && isBlankList(resource, records, query);
}

// The toolbar of a bare list, which has nothing to search or lay out, only the trash to look in. A first record comes
// without a Refresh button, since no row moves under the reader.
export function withoutTools(resource: Resource): Resource {
    return {
        ...resource,
        table: {
            ...resource.table,
            columns: [],
            searchable: false,
            filters: resource.table.filters.filter(isTrash),
            live: resource.table.live && { ...resource.table.live, auto: true },
            groups: undefined,
            board: undefined,
            calendar: undefined,
            planner: undefined,
        },
    };
}

// The table's own, or else the one that the menu shows the resource with.
export function blankListIcon(
    { table }: Pick<Resource, 'table'>,
    navigation: NavigationGroup[] | undefined,
    url: string,
): Icon | undefined {
    return table.emptyStateIcon ?? activeItem(navigation, url)?.icon;
}

export function blankListDescription(t: Translator, resource: Pick<Resource, 'pluralModelLabel'>, locale: string) {
    return t('table.empty_state.description_blank', { label: capitalized(resource.pluralModelLabel, locale) });
}
