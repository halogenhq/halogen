import {
    userStorageKey,
    type BulkActionNames,
    type Column,
    type ListLayout,
    type RecordActionState,
    type Records,
    type Resource,
    type SavedViews,
    type SortLevel,
    type TableLayout,
    type TableQuery,
} from '@halogenhq/core';
import {
    LIST_PROPS,
    LIST_SEARCH,
    RECORD_PROPS,
    searchDebounce,
    searchPlaceholder,
    type Selection,
} from '@halogenhq/core/table';
import { SearchIcon } from 'lucide-react';
import { useEffect, useEffectEvent, useState, type ComponentProps, type KeyboardEvent } from 'react';
import { fieldSurface } from '@/components/fields/control-state';
import { FiltersTrigger } from '@/components/filters/filters-button';
import type { FiltersProps } from '@/components/filters/table-filters';
import { AliasedIcon } from '@/components/icon';
import { RenderHook } from '@/components/render-hook';
import { Suspense } from '@/components/suspense';
import type { ActionRunner } from '@/components/actions/action-runner';
import type { EmbeddedTable } from '@/components/table/data-table-props';
import { ReorderToggle } from '@/components/table/reorder-controls';
import { ViewPopover } from '@/components/table/view-popover';
import { Input } from '@/components/ui/input';
import { WithSnapshot } from '@/hooks/use-snapshot';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { useAuth, usePanel } from '@/lib/panel-context';

// The toolbar's actions and the selection bar load apart from the list's own code, as the list shows.
const DataTableBulkBar = lazyExport(() => import('@/components/table/data-table-bulk-bar'), 'DataTableBulkBar');
const DataTableLive = lazyExport(() => import('@/components/table/data-table-live'), 'DataTableLive');
const DataTablePolling = lazyExport(() => import('@/components/table/data-table-polling'), 'DataTablePolling');

// How often a live list polls in a panel that no Reverb server reaches, in milliseconds.
const LIVE_POLLING = 15_000;

type Props = {
    resource: Resource;
    base: string;
    embedded?: EmbeddedTable;
    infinite: boolean;
    // A list that scrolls infinitely polls while it shows its first page alone, which a reload replaces.
    scrolledOn: boolean;
    // A phone's window, where the filters and View open as bottom sheets.
    narrow: boolean;
    // The selection bar's: the list's selection and what the bulk actions read of the page.
    selection: Selection;
    records: Records;
    query: TableQuery;
    runner: ActionRunner;
    toolbarStates: Record<string, RecordActionState>;
    bulkActions: BulkActionNames;
    onDeselected: () => void;
    reorder?: ComponentProps<typeof ReorderToggle>;
    filters?: FiltersProps;
    // The list's region width from which the filters sit beside it rather than behind their button.
    beside: '3xl' | '4xl' | null;
    // What View offers: the columns the viewer shows, whose sortable ones sort the list, and the layout they manage.
    shownColumns: Column[];
    layout: TableLayout;
    onLayout: (layout: TableLayout) => void;
    measure: (id: string) => number | undefined;
    title: string | undefined;
    onSort: (sort: string | undefined) => void;
    onGroup: (group: SortLevel | null) => void;
    onListLayout: (layout: ListLayout | undefined) => void;
    savedViews: SavedViews | null | undefined;
    // The page's, which tells the saved view that the list shows.
    url: string;
    onApplyView: (url: string) => void;
    // The searches that the inputs start from, which change only when something other than the inputs changes them.
    searched: Record<string, string>;
    onSearch: (searches: Record<string, string>) => void;
};

// The list's toolbar holds the searches as the user types them, so that a keystroke renders it alone, not the rows.
export function ListToolbar({
    resource,
    base,
    embedded,
    infinite,
    scrolledOn,
    narrow,
    selection,
    records,
    query,
    runner,
    toolbarStates,
    bulkActions,
    onDeselected,
    reorder,
    filters,
    beside,
    shownColumns,
    layout,
    onLayout,
    measure,
    title,
    onSort,
    onGroup,
    onListLayout,
    savedViews,
    url,
    onApplyView,
    searched,
    onSearch,
}: Props) {
    const panel = usePanel();
    const auth = useAuth();
    const t = useTranslator();
    const [drafts, setDrafts] = useState(searched);
    const [from, setFrom] = useState(searched);
    if (from !== searched) {
        setFrom(searched);
        setDrafts(searched);
    }
    // The inputs search as the user types, once they have been still for the table's debounce, unless the table
    // searches as an input loses the focus. `onSearch` skips the searches that the list already shows.
    const onBlur = resource.table.searchOnBlur === true;
    const debounce = searchDebounce(resource.table);
    const search = useEffectEvent(onSearch);
    useEffect(() => {
        if (onBlur) return;
        const timer = setTimeout(() => search(drafts), debounce);
        return () => clearTimeout(timer);
    }, [drafts, onBlur, debounce]);
    const input = (name: string) => ({
        value: drafts[name] ?? '',
        onValueChange: (value: string) => setDrafts((current) => ({ ...current, [name]: value })),
        onBlur: onBlur ? () => onSearch(drafts) : undefined,
        onKeyDown: onBlur
            ? (event: KeyboardEvent<HTMLInputElement>) => event.key === 'Enter' && onSearch(drafts)
            : undefined,
    });

    // A list that polls reloads its records alone, so its query, and with it the selection, stays. A list of a panel
    // that broadcasts refreshes as its records change, or polls when no Reverb server reaches it.
    const live = !embedded ? resource.table.live : undefined;
    const polling = resource.table.pollingInterval ?? (live && !panel.broadcasting ? LIVE_POLLING : undefined);
    const bulkBar = !reorder?.reordering && (resource.table.toolbarActions.length > 0 || resource.table.selectable);
    // The View button holds the sort, the group, the columns and the saved views, and on a narrow list the filters.
    // A calendar has its own order, and shows no column.
    const inCalendar = query.layout === 'calendar';
    const managesColumns = !inCalendar && resource.table.columns.some((column) => column.toggleable);
    const hasLayouts = !embedded && !!(resource.table.board ?? resource.table.calendar);
    const view =
        hasLayouts ||
        (!inCalendar && shownColumns.some((column) => column.sortable)) ||
        !!resource.table.groups?.length ||
        managesColumns ||
        !!savedViews
            ? {
                  table: resource.table,
                  columns: shownColumns,
                  sort: query.sort,
                  onSort,
                  layout: query.layout ?? undefined,
                  onLayout: hasLayouts ? onListLayout : undefined,
                  group: query.group,
                  onGroup,
                  columnManager: managesColumns ? { layout, measure, title, onApply: onLayout } : undefined,
                  savedViews: savedViews
                      ? { views: savedViews, url, base, layout, onApply: onApplyView, onLayout }
                      : undefined,
              }
            : undefined;
    const columnSearches = shownColumns.filter((column) => column.searchableIndividually);
    // A row with nothing to show takes no room, while it keeps the polling and the selection bar mounted.
    const showsControls =
        resource.table.searchable ||
        !!embedded?.actions ||
        !!live ||
        (!!polling && !!resource.table.pollingToggle) ||
        !!reorder ||
        !!filters ||
        !!view ||
        !!panel.renderHooks?.some((item) => item.hook === 'tableToolbarStart' || item.hook === 'tableToolbarEnd');

    return (
        <>
            {embedded?.actions && <div className="@xl/list:hidden">{embedded.actions}</div>}
            {/* The selection bar takes the row's place at the row's own height, so nothing under it moves. It sticks
                under the top bar, since picking more records scrolls the list a long way from it, but in a dialog, whose
                rows scroll under its own heading. */}
            <WithSnapshot source={selection} select={({ keys, allMatching }) => allMatching || keys.size > 0}>
                {(selected) => {
                    const selecting = !!bulkBar && selected;
                    return (
                        <div
                            data-list-selection={selecting && !embedded?.choosing ? '' : undefined}
                            className={cn(
                                'flex min-h-control min-w-0 items-center gap-2',
                                !showsControls && !selecting && 'hidden',
                                selecting &&
                                    !embedded?.choosing &&
                                    'sticky top-(--sticky-offset) z-sticky -my-2 bg-background py-2',
                            )}
                        >
                            {!selecting && <RenderHook hook="tableToolbarStart" />}
                            {!selecting && resource.table.searchable && (
                                <div className="relative min-w-0 flex-1 basis-40 @md/list:max-w-sm">
                                    <AliasedIcon
                                        alias="tablesSearchField"
                                        fallback={SearchIcon}
                                        className="absolute start-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
                                    />
                                    <Input
                                        {...input(LIST_SEARCH)}
                                        placeholder={searchPlaceholder(resource.table, t, panel.locale)}
                                        aria-label={t('table.search')}
                                        maxLength={1000}
                                        className={cn('h-control ps-8 text-ellipsis', fieldSurface)}
                                    />
                                </div>
                            )}
                            {/* Rendered on every page, since a selection made on another page outlives this one's rows. */}
                            {bulkBar && (
                                <Suspense
                                    fallback={selecting && <div aria-hidden="true" className="selection-bar flex-1" />}
                                >
                                    <DataTableBulkBar
                                        selection={selection}
                                        resource={resource}
                                        records={records}
                                        query={query}
                                        url={embedded?.url}
                                        runner={embedded?.runner ?? runner}
                                        states={toolbarStates}
                                        allowed={bulkActions}
                                        tableProp={embedded?.prop}
                                        onDeselected={onDeselected}
                                    />
                                </Suspense>
                            )}
                            {/* Grows from what it shows, so that its toolbar measures the row's room rather than its own width. */}
                            {embedded?.actions && (
                                <div className={cn('hidden min-w-0 flex-auto', !selecting && '@xl/list:block')}>
                                    {embedded.actions}
                                </div>
                            )}
                            {/* Hidden rather than gone while records are selected, so that the polling goes on. */}
                            <div className={cn('ms-auto flex shrink-0 items-center gap-2', selecting && 'hidden')}>
                                {live && panel.broadcasting && (
                                    <Suspense>
                                        <DataTableLive
                                            resource={resource.slug}
                                            auto={!!live.auto}
                                            only={LIST_PROPS}
                                            reset={infinite ? RECORD_PROPS : undefined}
                                        />
                                    </Suspense>
                                )}
                                {!!polling && (
                                    <Suspense>
                                        <DataTablePolling
                                            interval={polling}
                                            only={embedded ? [embedded.prop] : LIST_PROPS}
                                            reset={infinite ? RECORD_PROPS : undefined}
                                            toggle={!!resource.table.pollingToggle}
                                            storageKey={userStorageKey('polling', { auth, panel }, base)}
                                            held={scrolledOn}
                                        />
                                    </Suspense>
                                )}
                                {reorder && <ReorderToggle {...reorder} />}
                                {filters && (
                                    <div
                                        className={cn(
                                            'flex',
                                            view && 'hidden @md/list:flex',
                                            beside === '3xl' && '@3xl/list:hidden',
                                            beside === '4xl' && '@4xl/list:hidden',
                                        )}
                                    >
                                        <FiltersTrigger {...filters} sheet={narrow} />
                                    </div>
                                )}
                                {view && (
                                    <ViewPopover
                                        {...view}
                                        sheet={narrow}
                                        className={filters ? 'hidden @md/list:flex' : undefined}
                                    />
                                )}
                                {view && filters && (
                                    <ViewPopover
                                        {...view}
                                        sheet={narrow}
                                        className="@md/list:hidden"
                                        filters={filters}
                                        activeFilters={Object.keys(filters.values).length}
                                    />
                                )}
                                <RenderHook hook="tableToolbarEnd" />
                            </div>
                        </div>
                    );
                }}
            </WithSnapshot>

            {columnSearches.length > 0 && (
                <div className="flex flex-wrap items-center gap-2">
                    {columnSearches.map((column) => (
                        <Input
                            key={column.name}
                            {...input(column.name)}
                            placeholder={t('table.search_column', { label: column.label })}
                            aria-label={t('table.search_column', { label: column.label })}
                            maxLength={1000}
                            className={cn('h-control max-w-48 min-w-0 flex-1 basis-32 text-ellipsis', fieldSurface)}
                        />
                    ))}
                </div>
            )}
        </>
    );
}
