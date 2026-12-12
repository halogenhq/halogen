import {
    cellState,
    colorClass,
    isSafeUrl,
    linkCacheTags,
    MAX_COLUMN_WIDTH,
    MIN_COLUMN_WIDTH,
    orderedColumns,
    readLayout,
    recordCacheTag,
    recordKey,
    recordTitle,
    recordUrl,
    resourceCacheTag,
    userStorageKey,
    writeLayout,
    type ActionItem,
    type ContainerSize,
    type BulkActionNames,
    type RecordVersions,
    type FilterIndicator,
    type RecordAbilities,
    type RecordAbility,
    type RecordActionState,
    type RecordActionStates,
    type RecordGroup,
    type Records,
    type RecordUrls,
    type Resource,
    type ResourceRecord,
    type SavedViews,
    type TableQuery,
    type TableSummaries,
} from '@halogenhq/core';
import {
    GROUP,
    groupId,
    groupParam,
    groupRows,
    groupTitle,
    joinGroups,
    LIST_SEARCH,
    listsTableOrder,
    MAX_SORT_LEVELS,
    RECORD_PROPS,
    ROW_PROPS,
    searchPlaceholder,
    shownRecords,
    sortParam,
    TAB,
} from '@halogenhq/core/table';
import { besideFrom, sidebarSide } from '@halogenhq/core/filters';
import { router, usePage } from '@inertiajs/react';
import { SearchIcon, Settings2Icon } from 'lucide-react';
import { createColumnHelper, functionalUpdate, useTable, type SortingState } from '@tanstack/react-table';
import {
    Fragment,
    lazy,
    use,
    useCallback,
    useDeferredValue,
    useEffect,
    useId,
    useMemo,
    useRef,
    useState,
    type ReactNode,
} from 'react';
import { Suspense } from '@/components/suspense';
import { actionsOf } from '@/components/actions/action-group-menu';
import { useActionRunner, type ActionRunner } from '@/components/actions/action-runner';
import { isShown, recordActionRun, RowActions, rowSlots } from '@/components/actions/record-actions';
import {
    ACTIONS,
    ActionsCell,
    DataCell,
    EXPAND,
    ExpandCell,
    forwardToRowLink,
    isRowClick,
    recordColor,
    recordLinkColumn,
    rowLinkColumns,
    RowsContext,
    SELECT,
    SELECT_WIDTH,
    SelectPageCheckbox,
    SelectRowCheckbox,
    type RowsContextValue,
    type RowTarget,
} from '@/components/data-table-cells';
import { DataTableGrid, SKELETON_ROWS } from '@/components/data-table-grid';
import { DataTablePagination } from '@/components/data-table-pagination';
import { ReorderToggle } from '@/components/data-table-reorder';
import { DataTableScroll } from '@/components/data-table-scroll';
import { FiltersTrigger } from '@/components/filters/filters-button';
import { AliasedIcon } from '@/components/icon';
import { RenderHook, useRenderHook } from '@/components/render-hook';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Popover, PopoverContent, PopoverTrigger } from '@/components/ui/popover';
import { Skeleton } from '@/components/ui/skeleton';
import { Tabs, TabsContent } from '@/components/ui/tabs';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useBulkSelection } from '@/hooks/use-bulk-selection';
import { useFilterLabels } from '@/hooks/use-filter-labels';
import { useListQuery } from '@/hooks/use-list-query';
import { usePinnedOffsets, useScrollEdges, useStickyHeader } from '@/hooks/use-table-scrolling';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { listFeatures, type ClientTable, type ListFeatures } from '@/lib/table-features';

// The toolbar's actions and the selection bar load apart from the list's own code, as the list shows.
const DataTableBulkBar = lazy(() =>
    import('@/components/data-table-bulk-bar').then((module) => ({
        default: module.DataTableBulkBar,
    })),
);
// A list's cards, on a phone or for a columns layout, and a row's expansion, with the entries it shows, load as they
// first show.
const DataTableCards = lazy(() =>
    import('@/components/data-table-cards').then((module) => ({
        default: module.DataTableCards,
    })),
);
const RowExpansion = lazy(() =>
    import('@/components/data-table-expansion').then((module) => ({
        default: module.RowExpansion,
    })),
);
const ExpandToggle = lazy(() =>
    import('@/components/data-table-expansion').then((module) => ({
        default: module.ExpandToggle,
    })),
);
// A list's filters beside it, above, below or in a sidebar, load with the first list that has them.
const FiltersPanel = lazy(() =>
    import('@/components/filters/table-filters').then((module) => ({
        default: module.FiltersPanel,
    })),
);
// A list's tabs load with the first list that has them.
const DataTableTabs = lazy(() =>
    import('@/components/data-table-tabs').then((module) => ({
        default: module.DataTableTabs,
    })),
);
const DataTableGroupHeading = lazy(() =>
    import('@/components/data-table-group-row').then((module) => ({
        default: module.DataTableGroupHeading,
    })),
);
// What the toolbar's View button opens, the sort, the group, the column manager and the saved views, with the
// filters on a narrow list, loads as it first opens.
const DataTableView = lazy(() =>
    import('@/components/data-table-view').then((module) => ({
        default: module.DataTableView,
    })),
);
// The saved views' code, which lays the columns out as the user's default view does, loads with a list that keeps them.
const SavedViewLayout = lazy(() =>
    import('@/components/saved-views-menu').then((module) => ({
        default: module.SavedViewLayout,
    })),
);
// The modal of a table whose rows preview their record, which loads as a row first opens it.
const ViewModal = lazy(() =>
    import('@/components/actions/view-modal').then((module) => ({
        default: module.ViewModal,
    })),
);

// The empty state and the filters' chips show only on some visits, so the list's first load leaves their code out.
const DataTableEmpty = lazy(() =>
    import('@/components/data-table-empty').then((module) => ({
        default: module.DataTableEmpty,
    })),
);
const FilterIndicators = lazy(() =>
    import('@/components/filters/filter-indicators').then((module) => ({
        default: module.FilterIndicators,
    })),
);
const DataTableLive = lazy(() =>
    import('@/components/data-table-live').then((module) => ({ default: module.DataTableLive })),
);
const DataTablePolling = lazy(() =>
    import('@/components/data-table-polling').then((module) => ({
        default: module.DataTablePolling,
    })),
);

const helper = createColumnHelper<ListFeatures, ResourceRecord>();

const NO_CLIENT = { options: {}, state: {} };

/**
 * A table that another page embeds, such as a relation manager's under a record's edit page. Its state lives in the
 * page's query string under `namespace`, as `posts[page]`, its visits reload the page's prop `prop` alone, and its
 * rows link nowhere: their actions run under `recordUrl`, through `runnerFor`'s runner, which also renders their
 * modal. Its selection's actions run under `url`, through `runner`. A table `withoutPagination` shows its first
 * records alone, with no pager.
 */
export type EmbeddedTable = {
    namespace: string;
    prop: string;
    withoutPagination?: boolean;
    recordUrl: (record: ResourceRecord) => string;
    runnerFor: (record: ResourceRecord) => ActionRunner;
    url: string;
    runner: ActionRunner;
};

type Props = {
    resource: Resource;
    records: Records;
    can: RecordAbilities;
    recordUrls?: RecordUrls;
    recordActions?: RecordActionStates;
    bulkActions?: BulkActionNames;
    /** The version of each record that a bulk action requiring versions may select. */
    recordVersions?: RecordVersions;
    /**
     * What each of the toolbar's actions that run on no record is for the user, by name, and the list page's header
     * actions, of which the empty state offers those that the table names.
     */
    toolbarStates?: Record<string, RecordActionState>;
    headerActions?: ActionItem[];
    query: TableQuery;
    /** The groups of the page's records, in order, when the query groups them. */
    groups?: RecordGroup[] | null;
    /** The summaries of the columns that summarize their values, over the page's records and all the matching ones. */
    summaries?: TableSummaries | null;
    /** The chips of the custom filters that the query sets, by filter name, as their `indicators` give them. */
    filterIndicators?: Record<string, FilterIndicator[]> | null;
    /** How many records each tab with a badge keeps, by name, once the deferred prop arrives. */
    tabCounts?: Record<string, number> | null;
    /** Whether the search engine found more records than the list reads of it, so that the search should be refined. */
    searchCapped?: boolean;
    canCreate?: boolean;
    /** Other props of the page that read the list's query, such as its widgets', which each change of it reloads. */
    queryProps?: string[];
    embedded?: EmbeddedTable;
    /**
     * A simple resource's list, which edits its records in its modal: the URL of the list that opens the modal on a
     * record, which a row that the user may update leads to through a partial reload of `only`, rather than to the
     * record's edit page.
     */
    editInModal?: { url: (record: ResourceRecord) => string; only: string[] };
    /**
     * A row's expansion that the page draws from the row's own data, as the Activity page draws an entry's changes,
     * rather than the entries of the table's infolist, which load as the row opens.
     */
    renderExpansion?: (record: ResourceRecord) => ReactNode;
};

/** The container size of a table from which its rows' actions show their labels beside their icons. */
const ROW_ACTIONS_LABELED_FROM: ContainerSize = '4xl';

/** The rows that a list's first render shows, which the rest follow in a render of their own (React's deferred value). */
const EAGER_ROWS = 20;

/** How often a live list polls in a panel that no Reverb server reaches, in milliseconds. */
const LIVE_POLLING = 15_000;

const NO_RECORD_URLS: RecordUrls = {};
const NO_RECORD_ACTIONS: RecordActionStates = {};
const NO_STATES: RecordActionStates[string] = {};
const NO_BULK_ACTIONS: BulkActionNames = {};
const NO_RECORD_VERSIONS: RecordVersions = {};
const NO_QUERY_PROPS: string[] = [];
const NO_ACTIONS: ActionItem[] = [];
// What a row does on a click, which it sets aside while it moves by its handle: its link, its cells' edits and actions.
const SET_ASIDE: Pick<RowsContextValue, 'target' | 'edit' | 'columnAction' | 'clicks' | 'click'> = {
    target: () => null,
    edit: () => null,
    columnAction: () => null,
    clicks: () => false,
    click: () => {},
};

/**
 * A list's table. A client-side table, `clientSide` in its schema, sorts and searches its records in the browser with
 * the features that do it, in a chunk of their own, which its placeholder holds the place of until they load: TanStack
 * takes a table's features as it creates it, so the table is built once, with them, and searches from its first paint.
 */
export function DataTable(props: Props) {
    if (props.resource.table.clientSide && !props.embedded)
        return (
            <Suspense fallback={<DataTableLoading resource={props.resource} />}>
                <ClientDataTable {...props} />
            </Suspense>
        );
    return <ListTable {...props} />;
}

/** The features of every client-side table, loaded once, as the first one asks for them. */
let clientTable: Promise<ClientTable> | undefined;

function ClientDataTable(props: Props) {
    clientTable ??= import('@/lib/client-table-features').then((module) => module.clientTable);
    return <ListTable {...props} client={use(clientTable)} />;
}

/**
 * What a list whose records load after its page shows until they arrive: placeholders of its rows in the table's frame,
 * or of its cards where it lays its records out as cards, as on a phone.
 */
export function DataTableLoading({ resource }: { resource: Resource }) {
    const t = useTranslator();
    const narrow = useIsBelow('sm');
    const label = t('table.loading', { label: resource.pluralModelLabel });
    if (showsCards(resource, narrow)) return <CardsLoading label={label} />;
    const columns = Math.min(Math.max(resource.table.columns.length, 1), 4);
    return (
        <div role="status" className="flex flex-col divide-y overflow-hidden rounded-lg border">
            <span className="sr-only">{label}</span>
            {Array.from({ length: SKELETON_ROWS + 1 }, (_, row) => (
                <div key={row} aria-hidden className="flex gap-4 px-3 py-3">
                    {Array.from({ length: columns }, (_, column) => (
                        <Skeleton key={column} className="h-4 flex-1 motion-reduce:animate-none" />
                    ))}
                </div>
            ))}
        </div>
    );
}

/** Whether the list lays its records out as cards: always with a columns layout, and on a phone unless it opts out. */
function showsCards(resource: Resource, narrow: boolean) {
    return (
        (resource.table.columnsLayout ?? []).length > 0 || (narrow && resource.table.withoutStackedOnMobile !== true)
    );
}

/** Cards of placeholders in the place of a list's records, which `label` names to assistive technology. */
function CardsLoading({ label }: { label: string }) {
    return (
        <div role="status" className="flex flex-col gap-3">
            <span className="sr-only">{label}</span>
            {Array.from({ length: SKELETON_ROWS }, (_, index) => (
                <Skeleton key={index} className="h-24 rounded-lg motion-reduce:animate-none" />
            ))}
        </div>
    );
}

function ListTable({
    resource,
    records,
    can,
    recordUrls = NO_RECORD_URLS,
    recordActions = NO_RECORD_ACTIONS,
    bulkActions = NO_BULK_ACTIONS,
    recordVersions = NO_RECORD_VERSIONS,
    toolbarStates = NO_STATES,
    headerActions = NO_ACTIONS,
    query,
    groups,
    summaries,
    filterIndicators,
    tabCounts,
    searchCapped = false,
    canCreate = false,
    queryProps = NO_QUERY_PROPS,
    embedded,
    editInModal,
    renderExpansion,
    client,
}: Props & { client?: ClientTable }) {
    const { panel, auth, savedViews } = usePage<{
        savedViews?: SavedViews | null;
    }>().props;
    const t = useTranslator();
    const formattingLocale = panel.formattingLocale;
    const base = `${panel.path}/${resource.slug}`;
    const key = (record: ResourceRecord) => recordKey(resource, record);
    const allows = (record: ResourceRecord, ability: RecordAbility) => can[key(record)]?.includes(ability) ?? false;
    // A row leads where the table's `record_url` says, or else to the record's edit page, or its View page when
    // the user may only view it. An embedded table's rows open their actions instead, and so do the rows of a table
    // whose rows do something else on a click.
    const recordClick = resource.table.recordClick ?? 'page';
    const rowTarget = (record: ResourceRecord): RowTarget | null => {
        if (embedded || recordClick !== 'page') return null;
        const rowKey = key(record);
        if (Object.hasOwn(recordUrls, rowKey)) {
            const url = recordUrls[rowKey];
            return url === null || !isSafeUrl(url) ? null : { url, cacheTags: linkCacheTags(panel.path, url) };
        }
        const cacheTags = [resourceCacheTag(resource.slug), recordCacheTag(resource.slug, rowKey)];
        if (editInModal && allows(record, 'update'))
            return { url: editInModal.url(record), cacheTags: [], only: editInModal.only };
        if (allows(record, 'update')) return { url: `${recordUrl(base, resource, record)}/edit`, cacheTags };
        if (allows(record, 'view')) return { url: recordUrl(base, resource, record), cacheTags };
        return null;
    };
    // A record can be selected when it allows one of the table's bulk actions, or any record of a selectable table
    // whose page offers an action that reads the selection.
    const readers = actionsOf(resource.table.recordActions).filter((action) => action.selectedRecordsField);
    const readsSelection =
        resource.table.selectable === true &&
        records.data.some((record) => readers.some((action) => recordActions[key(record)]?.[action.name]));
    const isSelectable = (record: ResourceRecord) => readsSelection || Object.hasOwn(bulkActions, key(record));
    const selectable = records.data.some(isSelectable);
    const { [TAB]: tabValue, ...filters } = query.filters;
    const tabs = resource.table.tabs ?? [];
    const tab = typeof tabValue === 'string' ? tabValue : (resource.table.defaultTab ?? tabs[0]?.name);
    const tableGroups = resource.table.groups ?? [];
    const optionsUrl = base;
    const labels = useFilterLabels(resource.table.filters, filters, optionsUrl);
    const schemaColumns = useMemo(
        () => new Map(resource.table.columns.map((column) => [column.name, column])),
        [resource.table.columns],
    );
    const selection = useBulkSelection(query, records.data.filter(isSelectable).map(key));
    // A client-side table sorts and searches in the browser, and a list that scrolls infinitely joins its pages.
    const clientSide = !!client;
    const infinite = !!resource.table.infiniteScroll && !embedded;
    const tableId = useId();
    const tableElement = useRef<HTMLTableElement>(null);
    const frame = useRef<HTMLDivElement>(null);
    // The box that the table scrolls sideways in, in state so that a table mounted anew is measured anew.
    const [scrollBox, setScrollBox] = useState<HTMLDivElement | null>(null);
    const tableRef = useCallback((table: HTMLTableElement | null) => {
        tableElement.current = table;
        // The registry's table scrolls in the container it wraps itself in.
        setScrollBox(table?.parentElement instanceof HTMLDivElement ? table.parentElement : null);
    }, []);
    const head = useRef<HTMLTableSectionElement>(null);
    const listRunner = useActionRunner(
        resource.slug,
        base,
        embedded ? undefined : resource.table.recordActions,
        embedded ? undefined : 'resource',
    );
    const runnerFor = (record: ResourceRecord) => embedded?.runnerFor(record) ?? listRunner;

    // The viewer's layout of the table, which the browser keeps per user, panel and resource (D22), over the table's
    // own, with its density.
    const layoutKey = userStorageKey('layout', { auth, panel }, `${base}${embedded ? `:${embedded.namespace}` : ''}`);
    const density = resource.table.density ?? undefined;
    const [layout, setLayout] = useState(() => readLayout(layoutKey, resource.table.columns, density));
    useEffect(() => writeLayout(layoutKey, layout), [layoutKey, layout]);
    // The columns the viewer shows, in their order, of which the one that names each row holds its link.
    const shownColumns = orderedColumns(
        layout,
        resource.table.columns.map((column) => column.name),
    ).flatMap((name) => (layout.columnVisibility[name] === false ? [] : (schemaColumns.get(name) ?? [])));
    const linkColumns = rowLinkColumns(shownColumns, resource.recordTitleAttribute);
    const linkColumn = linkColumns[0];
    // The selection, the row's title and its actions stay in view as the other columns scroll sideways, as do the
    // columns that the viewer pins, after the selection. On a phone, the title would take the width that the rest
    // scrolls through, so it scrolls with them.
    const narrow = useIsBelow('sm');
    const actionsPosition = resource.table.recordActionsPosition ?? 'afterColumns';
    const title = !narrow && linkColumn && !layout.pinned.includes(linkColumn) ? linkColumn : undefined;
    // A row of every column would scroll sideways on a phone, so there each record is a card, unless the table opts
    // out, and a table with a columns layout lays its records out as cards at every width.
    const columnsLayout = resource.table.columnsLayout ?? [];
    const cards = showsCards(resource, narrow);
    // A reorderable table's rows move by their handles while the user reorders them, in the table's own order, which a
    // search, a filter or a sort ends.
    const reorderable = !!resource.table.reorderable && !embedded && !cards;
    const [reorderingOn, setReordering] = useState(false);
    const inTableOrder = listsTableOrder(query, resource.table);
    const reordering = reorderable && reorderingOn && inTableOrder;
    if (reorderingOn && !reordering) setReordering(false);
    // The table's expansion, which loads as a prop of the list's page, so that an embedded table has none.
    const expansion = embedded ? undefined : (resource.table.expansion ?? undefined);
    const expands = !!expansion || !!renderExpansion;
    const [expanded, setExpanded] = useState<Record<string, boolean>>({});
    const toggleExpanded = (rowKey: string) =>
        setExpanded((current) =>
            current[rowKey]
                ? Object.fromEntries(Object.entries(current).filter(([shown]) => shown !== rowKey))
                : resource.table.expandSingle
                  ? { [rowKey]: true }
                  : { ...current, [rowKey]: true },
        );
    // The View page of the record that a row previews, in a modal, which stays mounted as it closes.
    const [preview, setPreview] = useState<{ url: string; open: boolean } | null>(null);
    const columnPinning = useMemo(() => {
        const toggle = expands ? [EXPAND] : [];
        const lead = {
            afterColumns: [SELECT, ...toggle],
            beforeColumns: [SELECT, ...toggle, ACTIONS],
            beforeCells: [ACTIONS, SELECT, ...toggle],
        };
        return {
            start: [...lead[actionsPosition], ...layout.pinned, ...(title ? [title] : [])],
            end: actionsPosition === 'afterColumns' ? [ACTIONS] : [],
        };
    }, [actionsPosition, layout.pinned, title, expands]);
    // The table mounts anew as the list leaves its cards or a lazy part above it loads, and its scroller with it, which
    // these then measure again.
    useStickyHeader(scrollBox, head);
    useScrollEdges(frame, scrollBox);
    usePinnedOffsets(scrollBox, JSON.stringify(columnPinning));

    /** The width that the column with `id` renders at, which a pinned column keeps. */
    const widthOf = (id: string) =>
        tableElement.current?.querySelector<HTMLElement>(`th[data-column="${CSS.escape(id)}"]`)?.offsetWidth;

    const { loading, visit, visitOptions, sortBy, applyFilters, changeFilter, reset, searchInput } = useListQuery({
        resource,
        base,
        query,
        records,
        searchCapped,
        filters,
        tab,
        embedded,
        queryProps,
        client,
        infinite,
    });

    // A list that polls reloads its records alone, so its query, and with it the selection, stays. It pauses while a
    // save is in flight, which would otherwise race it for the save's toast (see `isWriting`).
    // A list that scrolls infinitely polls while it shows its first page alone, which a reload replaces.
    // A list of a panel that broadcasts refreshes as its records change, or polls when no Reverb server reaches it.
    const live = !embedded ? resource.table.live : undefined;
    const polling = resource.table.pollingInterval ?? (live && !panel.broadcasting ? LIVE_POLLING : undefined);
    const scrolledOn = infinite && records.data.length > records.per_page;

    // The column definitions change with the schema alone: what a cell needs from the records of a visit, their
    // links and actions, it reads from `RowsContext`, so a visit renders the new rows without rebuilding the columns.
    const columns = useMemo(
        () =>
            helper.columns([
                ...(selectable
                    ? [
                          helper.display({
                              id: SELECT,
                              size: SELECT_WIDTH,
                              enableHiding: false,
                              header: ({ table }) => <SelectPageCheckbox table={table} />,
                              cell: ({ row }) => row.getCanSelect() && <SelectRowCheckbox row={row} />,
                          }),
                      ]
                    : []),
                ...(expands
                    ? [
                          helper.display({
                              id: EXPAND,
                              size: SELECT_WIDTH,
                              enableHiding: false,
                              header: () => <span className="sr-only">{t('table.expand.label')}</span>,
                              cell: ({ row }) => <ExpandCell record={row.original} />,
                          }),
                      ]
                    : []),
                ...resource.table.columns.map((column) =>
                    helper.accessor((row) => row[column.name], {
                        id: column.name,
                        header: column.label,
                        enableSorting: column.sortable,
                        enableHiding: column.toggleable,
                        minSize: MIN_COLUMN_WIDTH,
                        maxSize: MAX_COLUMN_WIDTH,
                        cell: (info) => <DataCell column={column} value={info.getValue()} record={info.row.original} />,
                    }),
                ),
                helper.display({
                    id: ACTIONS,
                    header: () => <span className="sr-only">{t('table.actions.label')}</span>,
                    enableHiding: false,
                    cell: ({ row }) => <ActionsCell record={row.original} />,
                }),
            ]),
        [resource.table.columns, selectable, expands, t],
    );

    const sorting: SortingState = query.sort.map((level) => ({
        id: level.name,
        desc: level.descending,
    }));
    // A client-side table's options and state of the features that only it loads, which every list's types leave out.
    const { options: clientOptions, state: clientState } = client?.table(resource.table.columns, query) ?? NO_CLIENT;

    const table = useTable({
        ...clientOptions,
        features: client?.features ?? listFeatures,
        columns,
        data: records.data,
        getRowId: key,
        enableRowSelection: (row) => isSelectable(row.original),
        manualSorting: !clientSide,
        // A shift-click on a header adds its column to the sort, as the next level.
        enableMultiSort: true,
        maxMultiSortColCount: MAX_SORT_LEVELS,
        // With a default sort, a list the user stops sorting is sorted by default again, so the toggle only
        // flips the direction.
        enableSortingRemoval: !resource.table.defaultSort,
        state: {
            sorting,
            // The rows set their selection, expansion and actions aside while they move.
            columnVisibility: reordering
                ? { ...layout.columnVisibility, [SELECT]: false, [EXPAND]: false, [ACTIONS]: false }
                : layout.columnVisibility,
            columnOrder: layout.columnOrder,
            columnPinning,
            columnSizing: layout.columnSizing,
            rowSelection: selection.rowSelection,
            ...clientState,
        },
        onSortingChange: (updater) => {
            const next = functionalUpdate(updater, sorting);
            sortBy(sortParam(next.map((level) => ({ name: level.id, descending: level.desc }))));
        },
        onColumnVisibilityChange: (updater) =>
            setLayout((current) => ({
                ...current,
                columnVisibility: functionalUpdate(updater, current.columnVisibility),
            })),
        onColumnSizingChange: (updater) =>
            setLayout((current) => ({
                ...current,
                columnSizing: functionalUpdate(updater, current.columnSizing),
            })),
        onRowSelectionChange: selection.onRowSelectionChange,
    });

    // A long page shows its first rows at once, and the rest in a render of their own that doesn't hold the first paint.
    const settled = useDeferredValue(true, false);
    const rows = table.getRowModel().rows;
    // A client-side table's pages count the records that its search in the browser leaves, which its rows are.
    const paged = useMemo(
        () =>
            clientSide
                ? shownRecords(
                      records,
                      rows.map((row) => row.original),
                  )
                : records,
        [clientSide, records, rows],
    );
    const eagerRows = settled ? rows : rows.slice(0, EAGER_ROWS);
    // A grouped page's rows run under their groups' rows, and a collapsed group's rows hide.
    const [collapsed, setCollapsed] = useState<Record<string, boolean>>({});
    const runs = groupRows(eagerRows, query.group ? (infinite ? joinGroups(groups) : groups) : null);
    const isCollapsed = (group: RecordGroup | null) => !!group && !!collapsed[groupId(group)];
    const shownRows = runs.flatMap((run) => (isCollapsed(run.group) ? [] : run.rows));
    const rowIndexes = new Map(shownRows.map((row, index) => [row.id, index]));
    const toggleRow = (key: string) => {
        const row = shownRows.find((row) => row.id === key);
        if (row?.getCanSelect()) row.toggleSelected();
    };
    const groupSpec = tableGroups.find((group) => group.name === query.group?.name);
    /** The props of a group's row or heading: its title, and whether it collapses its records. */
    const groupProps = (group: RecordGroup) => ({
        title: groupTitle(group, groupSpec, t, formattingLocale),
        collapsible: !!groupSpec?.collapsible,
        collapsed: isCollapsed(group),
        onToggle: () =>
            setCollapsed((current) => ({
                ...current,
                [groupId(group)]: !current[groupId(group)],
            })),
    });

    // The rows' actions take the same slots on every row, which a slot keeps that any row of the page fills. Edit and
    // View only show inline where no row opens its record, as in a table `without_record_url`.
    const rowsOpenRecords = records.data.some((record) => rowTarget(record) !== null);
    // A row's actions with an icon show it alone, with their label as its name and tooltip, until the table is as wide
    // as `ROW_ACTIONS_LABELED_FROM`, unless they set where their labels show themselves.
    const rowItems = useMemo(
        () =>
            resource.table.recordActions.map((item) =>
                'group' in item ? item : { ...item, labeledFrom: item.labeledFrom ?? ROW_ACTIONS_LABELED_FROM },
            ),
        [resource.table.recordActions],
    );
    const slots = useMemo(() => rowSlots(rowItems, rowsOpenRecords), [rowItems, rowsOpenRecords]);
    // The render hooks of each row's actions, which share the actions' cell.
    const hasRowHooks =
        useRenderHook('tableRecordActionsBefore').length + useRenderHook('tableRecordActionsAfter').length > 0;
    const fills = (item: ActionItem | undefined) =>
        !!item && records.data.some((record) => isShown(item, recordActions[key(record)] ?? NO_STATES));
    const reserved = { primary: fills(slots.primary), menu: fills(slots.menu) };
    const selected = Object.keys(selection.rowSelection).filter((id) => selection.rowSelection[id]);
    /** How the record's actions run, from its row. */
    const recordRun = (record: ResourceRecord) =>
        recordActionRun(
            {
                items: resource.table.recordActions,
                states: recordActions[key(record)] ?? NO_STATES,
                resource,
                record,
                recordUrl: embedded?.recordUrl(record) ?? recordUrl(base, resource, record),
                runner: runnerFor(record),
                selected,
                tableProp: embedded?.prop,
            },
            t,
        );
    const tableActions = actionsOf(resource.table.recordActions);
    // The rows' versions as the latest visit sent them, which a write that waited for another sends.
    const versions = useRef(recordVersions);
    versions.current = recordVersions;
    const expansionId = (rowKey: string) => `${tableId}-expansion-${encodeURIComponent(rowKey)}`;
    const rowsByKey = new Map(shownRows.map((row) => [row.id, row]));
    /** Whether a click on the row of `record` does something besides following its link. */
    const clicks = (record: ResourceRecord, canSelect: boolean) =>
        (recordClick === 'select' && canSelect) ||
        (recordClick === 'expand' && expands) ||
        (recordClick === 'preview' && !embedded && allows(record, 'view'));
    const rowsContext: RowsContextValue = {
        target: rowTarget,
        selectRow: (id, selected, range) =>
            selection.toggle(
                id,
                selected,
                range,
                shownRows.filter((row) => row.getCanSelect()).map((row) => row.id),
            ),
        linkColumn: (record) => recordLinkColumn(linkColumns, record),
        title,
        panelPath: panel.path,
        focusableLinks: cards,
        newTab: resource.table.openRecordUrlInNewTab === true,
        columnAction: (record, name) => {
            const action = tableActions.find((candidate) => candidate.name === name);
            const { states, run } = recordRun(record);
            if (!action || !states[name] || states[name].disabled) return null;
            return { label: action.label, run: (trigger) => run(action, trigger) };
        },
        edit: (record, column) => {
            if (embedded || resource.table.readOnly === true || !allows(record, 'update')) return null;
            if (cellState(record, column.name)?.disabled === true) return null;
            const rowKey = key(record);
            return {
                url: `${recordUrl(base, resource, record)}/columns/${encodeURIComponent(column.name)}`,
                optionsUrl: `${base}/columns/${encodeURIComponent(column.name)}/options`,
                slug: resource.slug,
                keyName: resource.recordRouteKeyName,
                key: rowKey,
                version: () => versions.current[rowKey],
                // A reload of every page that the list joined would lose its scroll, so the write reloads its row.
                only: infinite ? ROW_PROPS : undefined,
            };
        },
        expandToggle: (record) => {
            const rowKey = key(record);
            return (
                <Suspense>
                    <ExpandToggle
                        expanded={!!expanded[rowKey]}
                        controls={expansionId(rowKey)}
                        title={recordTitle(resource, record)}
                        onToggle={() => toggleExpanded(rowKey)}
                    />
                </Suspense>
            );
        },
        actions: (record) => {
            const actions = (
                <RowActions
                    items={rowItems}
                    states={recordActions[key(record)] ?? NO_STATES}
                    resource={resource}
                    record={record}
                    recordUrl={embedded?.recordUrl(record) ?? recordUrl(base, resource, record)}
                    runner={runnerFor(record)}
                    view="link"
                    slots={slots}
                    reserved={reserved}
                    selected={selected}
                    tableProp={embedded?.prop}
                />
            );
            if (!hasRowHooks) return actions;
            return (
                <div className="flex items-center justify-end gap-3">
                    <RenderHook hook="tableRecordActionsBefore" recordKey={key(record)} />
                    {actions}
                    <RenderHook hook="tableRecordActionsAfter" recordKey={key(record)} />
                </div>
            );
        },
        expands,
        expansion: (record, rowKey) =>
            expanded[rowKey] &&
            (renderExpansion ? (
                <div id={expansionId(rowKey)}>{renderExpansion(record)}</div>
            ) : (
                expansion && (
                    <Suspense>
                        <RowExpansion
                            id={expansionId(rowKey)}
                            infolist={expansion}
                            url={base}
                            recordKey={rowKey}
                            title={recordTitle(resource, record)}
                        />
                    </Suspense>
                )
            )),
        row: (record) => rowsByKey.get(key(record)),
        tint: (record, index) => {
            const color = recordColor(record);
            if (color) return colorClass(color, 'tint');
            return resource.table.striped && index % 2 === 1 ? 'bg-inset' : undefined;
        },
        clicks,
        click: (event, record, toggleSelected) => {
            if (recordClick === 'page') return forwardToRowLink(event);
            if (event.type !== 'click' || !isRowClick(event) || !clicks(record, true)) return;
            if (recordClick === 'select') toggleSelected();
            else if (recordClick === 'expand') toggleExpanded(key(record));
            else setPreview({ url: recordUrl(base, resource, record), open: true });
        },
    };

    const narrowed = !!query.search || Object.keys(query.searchColumns).length > 0 || Object.keys(filters).length > 0;
    // The columns that the viewer shows and that search on their own, each with its input under the list's search.
    const columnSearches = shownColumns.filter((column) => column.searchableIndividually);
    // The filters open behind a button, unless the table lays them out beside the list, which they then are once the
    // list's region is wide enough for both, from `besideFrom`'s container size.
    const filtersLayout = resource.table.filtersLayout;
    const hasFilters = resource.table.filters.length > 0;
    const beside = hasFilters ? besideFrom(filtersLayout) : null;
    const filtersSide = beside ? sidebarSide(filtersLayout) : null;
    const activeFilters = Object.keys(filters).length;
    // The View button holds the sort, the group, the columns and the saved views, and on a narrow list the filters.
    const sortable = shownColumns.some((column) => column.sortable);
    const managesColumns = resource.table.columns.some((column) => column.toggleable);
    const keepsViews = !!savedViews && !embedded;
    const hasView = sortable || !!resource.table.groups?.length || managesColumns || keepsViews;
    const [viewOpen, setViewOpen] = useState<'narrow' | 'wide' | null>(null);
    // While records are selected, the selection bar takes the toolbar's place.
    const selecting = selection.allMatching || selected.length > 0;
    const filterProps = {
        table: resource.table,
        layout: filtersLayout,
        values: filters,
        labels,
        optionsUrl,
        onApply: applyFilters,
        onReset: reset,
    };
    // The filters' place while their controls load: a row of them, as tall as a filter's label and control.
    const filtersLoading = <Skeleton aria-hidden="true" className="h-16 w-full" />;
    const empty = (
        <Suspense>
            <DataTableEmpty
                resource={resource}
                narrowed={narrowed}
                createUrl={canCreate && !embedded && !editInModal ? `${base}/create` : null}
                headerActions={headerActions}
                states={toolbarStates}
                onReset={reset}
            />
        </Suspense>
    );

    /** Cards of placeholders in the place of the records, while a visit loads them or their cards' code loads. */
    const cardsLoading = <CardsLoading label={t('table.loading', { label: resource.pluralModelLabel })} />;

    /**
     * The rows or cards of a list that scrolls infinitely, which load the next page as their end shows. The scroll comes
     * with the table's own code: a lazy one would mount the rows again once it loaded, taking the focus out of them.
     */
    const scrolled = (content: ReactNode) =>
        infinite ? <DataTableScroll props={RECORD_PROPS}>{content}</DataTableScroll> : content;

    const heading = resource.table.heading;

    /** The View button and what it opens, with the filters too on a narrow list, whose button counts those that apply. */
    const view = (place: 'narrow' | 'wide', className?: string) => (
        <Popover
            open={viewOpen === place}
            onOpenChange={(open) => setViewOpen(open ? place : null)}
            presentation={narrow ? 'sheet' : 'popover'}
        >
            <PopoverTrigger render={<Button variant="outline" className={className} />}>
                <Settings2Icon aria-hidden="true" />
                {t('table.view')}
                {place === 'narrow' && activeFilters > 0 && (
                    <>
                        <span className="filter-count" aria-hidden="true">
                            {activeFilters}
                        </span>
                        <span className="sr-only">{t('table.filters.active', { count: activeFilters })}</span>
                    </>
                )}
            </PopoverTrigger>
            <PopoverContent align="end" className="responsive-dialog w-80 max-w-(--available-width) p-4">
                <Suspense fallback={<Skeleton aria-hidden="true" className="h-32 w-full" />}>
                    <DataTableView
                        table={resource.table}
                        columns={shownColumns}
                        sort={query.sort}
                        onSort={sortBy}
                        group={query.group}
                        onGroup={(group) => visit({ [GROUP]: groupParam(resource.table, group), page: undefined })}
                        columnManager={
                            managesColumns ? { layout, measure: widthOf, title, onApply: setLayout } : undefined
                        }
                        savedViews={
                            keepsViews && savedViews
                                ? {
                                      views: savedViews,
                                      base,
                                      layout,
                                      onApply: (url) => router.visit(url, visitOptions),
                                      onLayout: setLayout,
                                  }
                                : undefined
                        }
                        filters={
                            place === 'narrow' ? { ...filterProps, onApplied: () => setViewOpen(null) } : undefined
                        }
                    />
                </Suspense>
            </PopoverContent>
        </Popover>
    );

    const listBody = (
        <>
            {/*
             * The toolbar, on one row at every width: the search, the toolbar's actions, which move into a "More" menu
             * as the row narrows, then the Filters and View buttons, or on a narrow list a View button that holds the
             * filters too. While records are selected, the selection bar takes the row's place, at the row's own
             * height, one control high, so that nothing under it moves.
             */}
            <div className="flex min-h-(--control-h) min-w-0 items-center gap-2">
                {!selecting && <RenderHook hook="tableToolbarStart" />}
                {!selecting && resource.table.searchable && (
                    <div className="relative min-w-0 flex-1 basis-40 @md/list:max-w-sm">
                        <AliasedIcon
                            alias="tablesSearchField"
                            fallback={SearchIcon}
                            className="absolute start-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
                        />
                        <Input
                            {...searchInput(LIST_SEARCH)}
                            placeholder={searchPlaceholder(resource.table, t, panel.locale)}
                            aria-label={t('table.search')}
                            maxLength={1000}
                            className="ps-8"
                        />
                    </div>
                )}
                {/* Rendered on every page, since a selection made on another page outlives this one's rows. */}
                {!reordering && (resource.table.toolbarActions.length > 0 || resource.table.selectable) && (
                    <Suspense fallback={selecting && <div aria-hidden="true" className="selection-bar flex-1" />}>
                        <DataTableBulkBar
                            table={table}
                            selection={selection}
                            resource={resource}
                            records={records}
                            query={query}
                            base={embedded?.url ?? base}
                            runner={embedded?.runner ?? listRunner}
                            states={toolbarStates}
                            versions={recordVersions}
                            allowed={bulkActions}
                            tableProp={embedded?.prop}
                            onDeselected={() => tableElement.current?.caption?.focus()}
                        />
                    </Suspense>
                )}
                {/* Hidden rather than gone while records are selected, so that the polling goes on. */}
                <div className={cn('ms-auto flex shrink-0 items-center gap-2', selecting && 'hidden')}>
                    {live && panel.broadcasting && (
                        <Suspense>
                            <DataTableLive
                                resource={resource.slug}
                                auto={!!live.auto}
                                only={[...RECORD_PROPS, 'tabCounts']}
                                reset={infinite ? RECORD_PROPS : undefined}
                            />
                        </Suspense>
                    )}
                    {!!polling && (
                        <Suspense>
                            <DataTablePolling
                                interval={polling}
                                only={embedded ? [embedded.prop] : [...RECORD_PROPS, 'tabCounts']}
                                reset={infinite ? RECORD_PROPS : undefined}
                                toggle={!!resource.table.pollingToggle}
                                storageKey={userStorageKey('polling', { auth, panel }, base)}
                                held={scrolledOn}
                            />
                        </Suspense>
                    )}
                    {reorderable && (
                        <ReorderToggle reordering={reordering} onToggle={setReordering} inTableOrder={inTableOrder} />
                    )}
                    {hasFilters && (
                        <div
                            className={cn(
                                'flex',
                                hasView && 'hidden @md/list:flex',
                                beside === '3xl' && '@3xl/list:hidden',
                                beside === '4xl' && '@4xl/list:hidden',
                            )}
                        >
                            <FiltersTrigger {...filterProps} sheet={narrow} />
                        </div>
                    )}
                    {hasView && view('wide', hasFilters ? 'hidden @md/list:flex' : undefined)}
                    {hasView && hasFilters && view('narrow', '@md/list:hidden')}
                    <RenderHook hook="tableToolbarEnd" />
                </div>
            </div>

            {columnSearches.length > 0 && (
                <div className="flex flex-wrap items-center gap-2">
                    {columnSearches.map((column) => (
                        <Input
                            key={column.name}
                            {...searchInput(column.name)}
                            placeholder={t('table.search_column', { label: column.label })}
                            aria-label={t('table.search_column', { label: column.label })}
                            maxLength={1000}
                            className="max-w-48 min-w-0 flex-1 basis-32"
                        />
                    ))}
                </div>
            )}

            {beside === '3xl' && filtersLayout !== 'belowContent' && (
                <div className="hidden @3xl/list:block">
                    <Suspense fallback={filtersLoading}>
                        <FiltersPanel {...filterProps} />
                    </Suspense>
                </div>
            )}

            {resource.table.filters.some((filter) => filters[filter.name] !== undefined) && (
                <Suspense>
                    <FilterIndicators
                        filters={resource.table.filters}
                        values={filters}
                        labels={labels}
                        indicators={filterIndicators ?? undefined}
                        onChange={changeFilter}
                        onReset={reset}
                    />
                </Suspense>
            )}

            {scrolled(
                cards ? (
                    <RowsContext value={rowsContext}>
                        {rows.length ? (
                            <Suspense fallback={cardsLoading}>
                                {runs.map((run, index) => (
                                    <Fragment key={run.group ? groupId(run.group) : `rows-${index}`}>
                                        {run.group && <DataTableGroupHeading {...groupProps(run.group)} />}
                                        {!isCollapsed(run.group) && (
                                            <DataTableCards
                                                label={
                                                    run.group
                                                        ? groupTitle(run.group, groupSpec, t, formattingLocale)
                                                        : (heading ?? resource.navigationLabel)
                                                }
                                                records={run.rows.map((row) => row.original)}
                                                recordKey={key}
                                                columns={shownColumns}
                                                layout={columnsLayout}
                                                grid={resource.table.contentGrid}
                                                linkColumn={linkColumn}
                                                loading={loading}
                                            />
                                        )}
                                    </Fragment>
                                ))}
                            </Suspense>
                        ) : loading ? (
                            cardsLoading
                        ) : (
                            <div className="rounded-lg border">{empty}</div>
                        )}
                    </RowsContext>
                ) : (
                    <DataTableGrid
                        table={table}
                        resource={resource}
                        layout={layout}
                        schemaColumns={schemaColumns}
                        runs={runs}
                        multiSort={
                            sorting.length > 1 &&
                            shownColumns.some((column) => column.name === sorting[0].id && column.sortable)
                        }
                        loading={loading}
                        frame={frame}
                        head={head}
                        tableRef={tableRef}
                        rowsContext={reordering ? { ...rowsContext, ...SET_ASIDE } : rowsContext}
                        onRowToggle={toggleRow}
                        rowIndexes={rowIndexes}
                        groupProps={groupProps}
                        isCollapsed={isCollapsed}
                        empty={empty}
                        summaries={summaries}
                        reordering={reordering ? { base } : undefined}
                    />
                ),
            )}

            {searchCapped && (
                <p role="status" className="text-sm text-muted-foreground">
                    {t('table.search_capped')}
                </p>
            )}

            {!embedded?.withoutPagination && !infinite && (
                <DataTablePagination
                    records={paged}
                    table={resource.table}
                    searchCapped={searchCapped}
                    onChange={visit}
                />
            )}

            {beside && filtersLayout === 'belowContent' && (
                <div className="hidden @3xl/list:block">
                    <Suspense fallback={filtersLoading}>
                        <FiltersPanel {...filterProps} />
                    </Suspense>
                </div>
            )}
        </>
    );
    // A sidebar of filters sits before or after the list where its region holds both, and behind the Filters button in
    // a narrower one.
    const list = (
        <div className={cn('flex min-w-0 flex-col gap-4', filtersSide && '@4xl/list:flex-row @4xl/list:items-start')}>
            {filtersSide && (
                <aside
                    aria-label={t('table.filters.label')}
                    className={cn('hidden w-aside shrink-0 @4xl/list:block', filtersSide === 'end' && 'order-last')}
                >
                    <Suspense fallback={filtersLoading}>
                        <FiltersPanel {...filterProps} />
                    </Suspense>
                </aside>
            )}
            <div className="flex min-w-0 flex-1 flex-col gap-4">{listBody}</div>
        </div>
    );
    const tabbed = tabs.length > 0 && tab !== undefined;

    return (
        <div data-halogen-table="" className="@container/list flex min-w-0 flex-col gap-4">
            {keepsViews && savedViews && (
                <Suspense>
                    <SavedViewLayout views={savedViews} onLayout={setLayout} />
                </Suspense>
            )}
            {(heading || resource.table.description) && (
                <div className="flex flex-col gap-1">
                    {heading && <h2 className="font-medium">{heading}</h2>}
                    {resource.table.description && (
                        <p className="text-sm text-muted-foreground">{resource.table.description}</p>
                    )}
                </div>
            )}
            {!embedded && <RenderHook hook="listRecordsTabsStart" />}
            {tabbed ? (
                // The URL's tab is the tabs' value, which a visit changes. The tabs' list loads beside the panel,
                // never around it, so that the list stays mounted as it does.
                <Tabs
                    value={tab}
                    onValueChange={(name) => name !== null && visit({ tab: name, page: undefined })}
                    className="gap-4"
                >
                    <Suspense
                        fallback={<Skeleton aria-hidden="true" className="h-9 w-64 max-w-full pointer-coarse:h-12" />}
                    >
                        <DataTableTabs
                            tabs={tabs}
                            active={tab}
                            counts={tabCounts ?? undefined}
                            countLimit={resource.table.countLimit}
                            label={resource.navigationLabel}
                        />
                    </Suspense>
                    {!embedded && <RenderHook hook="listRecordsTabsEnd" />}
                    <TabsContent value={tab} className="flex flex-col">
                        {list}
                    </TabsContent>
                </Tabs>
            ) : (
                <>
                    {!embedded && <RenderHook hook="listRecordsTabsEnd" />}
                    {list}
                </>
            )}
            {!embedded && listRunner.modal}
            {preview && (
                <Suspense>
                    <ViewModal
                        url={preview.url}
                        open={preview.open}
                        onOpenChange={(open) => setPreview({ ...preview, open })}
                        finalFocus={() => null}
                        onClosed={() => setPreview(null)}
                    />
                </Suspense>
            )}
        </div>
    );
}
