import type { Icon, NavigationGroup, Paginator, Records, Resource, TableQuery } from './contract.gen';
import { capitalized, type Translator } from './i18n';
import { activeItem } from './navigation';
import { isNarrowed } from './table-query';

// Whether the resource has no record yet, as far as the page knows without asking the server: whatever may leave records
// out, such as a tab, a filter at its default, a lens or a filter of the trashed records, says no. A board or a calendar may hold records that it doesn't show.
export function isBlankList(
    { lens, table }: Pick<Resource, 'lens' | 'table'>,
    records?: Records | null,
    query?: TableQuery | null,
): boolean {
    if (!records || !query || records.data.length > 0) return false;
    const isFirstPage = !((records as Paginator).current_page > 1) && !query.cursor;
    return (
        isFirstPage &&
        !lens &&
        !table.tabs?.length &&
        !query.layout &&
        Object.keys(query.filters).length === 0 &&
        !isNarrowed(query, table) &&
        !table.filters.some((filter) => filter.component === 'TrashedFilter')
    );
}

// Whether the New button stands in the empty state rather than in the page's header, unless the host draws that itself.
export function emptyStateCreates(
    resource: Pick<Resource, 'lens' | 'table'>,
    records?: Records | null,
    query?: TableQuery | null,
): boolean {
    return !resource.table.emptyStateComponent && isBlankList(resource, records, query);
}

// The toolbar of a blank list, which has nothing to search or lay out. What keeps the list fresh stays.
export function withoutTools(resource: Resource): Resource {
    return {
        ...resource,
        table: {
            ...resource.table,
            columns: [],
            searchable: false,
            groups: undefined,
            board: undefined,
            calendar: undefined,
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
