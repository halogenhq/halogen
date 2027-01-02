import {
    userStorageKey,
    type BulkActionNames,
    type Column,
    type ListLayout,
    type RecordActionState,
    type Records,
    type Resource,
    type SortLevel,
    type TableLayout,
    type TableQuery,
} from '@halogenhq/core';
import { filtersInlineFrom, PROMOTED_BESIDE_SEARCH, promotedFilters } from '@halogenhq/core/filters';
import {
    LIST_PROPS,
    LIST_SEARCH,
    RECORD_PROPS,
    searchDebounce,
    searchPlaceholder,
    headingsSort,
    showsCards,
    type Selection,
} from '@halogenhq/core/table';
import { isComposing } from '@ui-sdk/core';
import {
    useEffect,
    useEffectEvent,
    useState,
    type ComponentProps,
    type KeyboardEvent,
    type ReactNode,
    useRef,
} from 'react';
import { FiltersTrigger } from '@/components/filters/filters-button';
import type { FiltersProps } from '@/components/filters/table-filters';
import { RenderHook } from '@/components/render-hook';
import { PauseIcon } from 'lucide-react';
import { Suspense } from '@/components/suspense';
import type { ActionRunner } from '@/components/actions/action-runner';
import type { EmbeddedTable } from '@/components/table/data-table-props';
import { ListSearch } from '@/components/table/list-search';
import { ReorderToggle } from '@/components/table/reorder-controls';
import { DisplayPopover } from '@/components/table/display-popover';
import { Input } from '@/components/ui/input';
import { Skeleton } from '@/components/ui/skeleton';
import { useIsLive } from '@/hooks/use-polling';
import type { Slot } from '@/hooks/use-slot';
import { cn } from '@/lib/cn';
import { useInlineChips } from '@/hooks/use-inline-chips';
import { Button } from '@/components/patterns/button';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { useAuth, usePanel } from '@/lib/panel-context';

// The toolbar's actions and the selection's load apart from the list's own code, as the list shows.
const DataTableBulkBar = lazyExport(() => import('@/components/table/data-table-bulk-bar'), 'DataTableBulkBar');
const DataTableLive = lazyExport(() => import('@/components/table/data-table-live'), 'DataTableLive');
const DataTablePolling = lazyExport(() => import('@/components/table/data-table-polling'), 'DataTablePolling');

// Only a list that promotes some of its filters shows them.
const PromotedFilters = lazyExport(() => import('@/components/filters/promoted-filters'), 'PromotedFilters');
// Only a list with a board or a calendar shows it.
const ListLayoutSwitch = lazyExport(() => import('@/components/table/list-layout-switch'), 'ListLayoutSwitch');

const HIDDEN_FROM = { '3xl': '@3xl/list:hidden', '4xl': '@4xl/list:hidden' };

// How often a live list without an interval of its own polls while no socket reaches it, in milliseconds.
const LIVE_POLLING = 15_000;

type Props = {
    resource: Resource;
    base: string;
    embedded?: EmbeddedTable;
    infinite: boolean;
    // A list that scrolls infinitely polls while it shows its first page alone, which a reload replaces.
    scrolledOn: boolean;
    // A phone's window, where the filters and Display open as bottom sheets.
    narrow: boolean;
    // The selection bar's: the list's selection and what the bulk actions read of the page.
    selection: Selection;
    records: Records;
    query: TableQuery;
    runner: ActionRunner;
    toolbarStates: Record<string, RecordActionState>;
    bulkActions: BulkActionNames;
    // Where the selection bar shows, of a list whose records have actions to select them for.
    bar: Slot | undefined;
    onClear: () => void;
    onDeselected: () => void;
    reorder?: ComponentProps<typeof ReorderToggle>;
    filters?: FiltersProps;
    // The list's region width from which the filters sit beside it rather than behind their button.
    beside: '3xl' | '4xl' | null;
    // What Display offers: the columns the viewer shows, whose sortable ones sort the list, and the layout they manage.
    shownColumns: Column[];
    layout: TableLayout;
    onLayout: (layout: TableLayout) => void;
    measure: (id: string) => number | undefined;
    title: string | undefined;
    onSort: (sort: string | undefined) => void;
    onGroup: (group: SortLevel | null) => void;
    onListLayout: (layout: ListLayout | undefined) => void;
    // The saved views' menu, which a phone keeps under Display.
    viewsMenu?: ReactNode;
    // The applied filters' chips, on the toolbar's own line where they fit, and on one under it otherwise.
    chips?: ReactNode;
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
    bar,
    onClear,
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
    viewsMenu,
    chips,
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
            ? (event: KeyboardEvent<HTMLInputElement>) =>
                  event.key === 'Enter' && !isComposing(event) && onSearch(drafts)
            : undefined,
    });
    // At once, since nothing more is coming.
    const clearSearch = () => {
        const next = { ...drafts, [LIST_SEARCH]: '' };
        setDrafts(next);
        onSearch(next);
    };

    // A list that polls reloads its records alone, so its query, and with it the selection, stays. A live list
    // refreshes as its records change, and polls while the socket that says so isn't open.
    const live = !embedded ? resource.table.live : undefined;
    const isLive = useIsLive(LIST_PROPS) && !embedded;
    const polling = isLive ? undefined : (resource.table.pollingInterval ?? (live ? LIVE_POLLING : undefined));
    // The Display button holds the sort, the group and the columns.
    // A calendar has its own order, and shows no column.
    const inCalendar = query.layout === 'calendar';
    // A board's cards show the columns with a place on them, but for the one that its columns say.
    const board = query.layout === 'board' ? resource.table.board : undefined;
    const managesColumns =
        !inCalendar &&
        resource.table.columns.some(
            (column) => column.toggleable && (!board || (!!column.card && column.name !== board.column)),
        );
    const hasLayouts = !embedded && !!(resource.table.board ?? resource.table.calendar);
    const displaysMore =
        (!query.layout && !!resource.table.groups?.length) || managesColumns || (narrow && !!viewsMenu);
    const sorts = !inCalendar && shownColumns.some((column) => column.sortable);
    const promoted = promotedFilters(resource.table);
    const promotedBelow = promoted.length > PROMOTED_BESIDE_SEARCH;
    const promotedButtons = filters && promoted.length > 0 && (
        <Suspense fallback={<Skeleton aria-hidden="true" className="h-8 w-24" />}>
            <PromotedFilters {...filters} filters={promoted} />
        </Suspense>
    );
    const inlineFrom = filtersInlineFrom(resource.table, beside);
    const columnSearches = shownColumns.filter((column) => column.searchableIndividually);
    const controls =
        resource.table.searchable ||
        (!!live && !live.auto && !!panel.broadcasting) ||
        (!!polling && !!resource.table.pollingToggle) ||
        !!reorder ||
        !!viewsMenu ||
        !!panel.renderHooks?.some((item) => item.hook === 'tableToolbarStart' || item.hook === 'tableToolbarEnd') ||
        // Behind their button at every width, or with a filter or a chip on the row.
        (!!filters && (!beside || promoted.length > 0 || !!chips));
    // Where the headings give each order, a Display with nothing but the sort takes no row of its own.
    const display =
        hasLayouts ||
        displaysMore ||
        (sorts && (controls || showsCards(resource, narrow) || !headingsSort(resource.table, shownColumns)))
            ? {
                  table: resource.table,
                  columns: shownColumns,
                  sort: query.sort,
                  onSort,
                  layout: query.layout ?? undefined,
                  onLayout: hasLayouts ? onListLayout : undefined,
                  group: query.group,
                  onGroup,
                  columnManager: managesColumns ? { layout, measure, title, onChange: onLayout } : undefined,
                  viewsMenu: narrow ? viewsMenu : undefined,
              }
            : undefined;
    const hasControls = controls || !!display;
    // Where the row has something to show: an embedded table's actions stand above a narrow one, and filters laid out
    // beside the list leave their button on a narrow one alone.
    const until = hasControls || embedded?.actions || !filters ? undefined : beside;

    const toolbar = useRef<HTMLDivElement>(null);
    const chipsPlace = useRef<HTMLDivElement>(null);
    useInlineChips(toolbar, chipsPlace, !!chips);

    return (
        <>
            {embedded?.actionsAbove && embedded.actions && <div className="@xl/list:hidden">{embedded.actions}</div>}
            <div
                ref={toolbar}
                className={cn(
                    'group/toolbar grid min-w-0 grid-cols-[minmax(0,1fr)_auto] items-center @max-3xs/list:items-start data-with-actions:@max-xs/list:items-start gap-x-2 data-inline-chips:grid-cols-[minmax(0,auto)_minmax(0,1fr)_auto]',
                    // A row with nothing to show takes no room, while it keeps the polling and the bulk actions mounted.
                    !hasControls &&
                        !filters &&
                        (!embedded?.actions ? 'hidden' : embedded.actionsAbove && 'hidden @xl/list:grid'),
                    until && HIDDEN_FROM[until],
                )}
                data-hidden-from={until ?? undefined}
                data-with-actions={(embedded?.actions && !embedded.actionsAbove) || undefined}
            >
                <div className="flex min-h-8 min-w-0 items-center gap-2 @max-3xs/list:flex-wrap group-data-with-actions/toolbar:@max-xs/list:flex-wrap">
                    <RenderHook hook="tableToolbarStart" />
                    {resource.table.searchable && (
                        <ListSearch
                            {...input(LIST_SEARCH)}
                            placeholder={searchPlaceholder(resource.table, t, panel.locale)}
                            onClear={clearSearch}
                            hasShortcut={!embedded}
                        />
                    )}
                    {promotedButtons && !promotedBelow && (
                        <div className="hidden min-w-0 items-center gap-2 @3xl/list:flex">{promotedButtons}</div>
                    )}
                    {filters && (
                        <div className={cn('flex flex-none', inlineFrom && HIDDEN_FROM[inlineFrom])}>
                            <FiltersTrigger {...filters} sheet={narrow} />
                        </div>
                    )}
                    {/* Rendered on every page, since a selection made on another page outlives this one's rows. */}
                    {bar && (
                        <Suspense>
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
                                bar={bar}
                                offersPage={query.layout === 'board'}
                                onClear={onClear}
                                onDeselected={onDeselected}
                            />
                        </Suspense>
                    )}
                    {/* On a wide row it grows from what it shows, so that its toolbar measures the row's room rather than its own width. On a narrow one it gives up its room before the search does. */}
                    {embedded?.actions && (
                        <div
                            className={cn(
                                'min-w-0 @xl/list:block @xl/list:flex-auto',
                                embedded.actionsAbove
                                    ? 'hidden'
                                    : 'min-w-9 flex-[0_999_auto] @max-xl/list:pointer-coarse:min-w-11',
                            )}
                        >
                            {embedded.actions}
                        </div>
                    )}
                </div>
                {chips && (
                    <div
                        ref={chipsPlace}
                        className="min-w-0 not-group-data-inline-chips/toolbar:col-span-full not-group-data-inline-chips/toolbar:row-start-2"
                    >
                        <div className="w-fit max-w-full group-data-inline-chips/toolbar:w-max group-data-inline-chips/toolbar:max-w-none not-group-data-inline-chips/toolbar:*:mt-3">
                            {chips}
                        </div>
                    </div>
                )}
                <div className="flex shrink-0 items-center gap-2">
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
                        <Suspense
                            fallback={
                                resource.table.pollingToggle && (
                                    <Button variant="outline" size="icon" aria-hidden="true" disabled>
                                        <PauseIcon aria-hidden="true" />
                                    </Button>
                                )
                            }
                        >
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
                    {!narrow && viewsMenu}
                    {hasLayouts && (
                        <div className="hidden @2xl/list:block">
                            <Suspense fallback={<Skeleton aria-hidden="true" className="h-8 w-20" />}>
                                <ListLayoutSwitch
                                    compact
                                    table={resource.table}
                                    layout={query.layout ?? undefined}
                                    onLayout={onListLayout}
                                />
                            </Suspense>
                        </div>
                    )}
                    {display && (
                        <DisplayPopover
                            {...display}
                            sheet={narrow}
                            // The toolbar's own switch leaves a button that holds nothing else empty.
                            className={cn(!displaysMore && !sorts && '@2xl/list:hidden')}
                        />
                    )}
                    <RenderHook hook="tableToolbarEnd" />
                </div>
            </div>

            {promotedButtons && promotedBelow && (
                <div className="hidden flex-wrap items-center gap-2 @3xl/list:flex">{promotedButtons}</div>
            )}

            {columnSearches.length > 0 && (
                <div className="flex flex-wrap items-center gap-2">
                    {columnSearches.map((column) => (
                        <Input
                            key={column.name}
                            {...input(column.name)}
                            placeholder={t('table.search_column', { label: column.label })}
                            aria-label={t('table.search_column', { label: column.label })}
                            maxLength={1000}
                            className="max-w-48 min-w-0 flex-1 basis-32 text-ellipsis"
                        />
                    ))}
                </div>
            )}
        </>
    );
}
