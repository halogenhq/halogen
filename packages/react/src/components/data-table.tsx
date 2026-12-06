import {
    defaultLayout,
    isSafeUrl,
    linkCacheTags,
    MAX_COLUMN_WIDTH,
    MIN_COLUMN_WIDTH,
    readLayout,
    readStorage,
    recordCacheTag,
    recordKey,
    recordUrl,
    removeStorage,
    resourceCacheTag,
    userStorageKey,
    writeLayout,
    writeStorage,
    type ActionItem,
    type Alignment,
    type Breakpoint,
    type BulkActionNames,
    type RecordVersions,
    type Column,
    type Filter,
    type FilterValue,
    type RecordAbilities,
    type RecordAbility,
    type RecordActionState,
    type RecordActionStates,
    type Records,
    type RecordUrls,
    type Resource,
    type ResourceRecord,
    type TableQuery,
} from '@halogenhq/core';
import { Link, router, usePage, usePoll } from '@inertiajs/react';
import { cn } from 'cn';
import {
    columnOrderingFeature,
    columnSizingFeature,
    columnVisibilityFeature,
    createColumnHelper,
    functionalUpdate,
    rowSelectionFeature,
    rowSortingFeature,
    tableFeatures,
    useTable,
    type Column as TanStackColumn,
    type SortingState,
} from '@tanstack/react-table';
import { ArrowDownIcon, ArrowUpDownIcon, ArrowUpIcon, CircleHelpIcon, Columns3Icon, SearchIcon } from 'lucide-react';
import {
    createContext,
    lazy,
    Suspense,
    use,
    useDeferredValue,
    useEffect,
    useMemo,
    useRef,
    useState,
    type CSSProperties,
    type MouseEvent as ReactMouseEvent,
    type ReactNode,
} from 'react';
import { announce } from '@ui-sdk/core';
import { actionsOf } from '@/components/actions/action-group-menu';
import { useActionRunner, type ActionRunner } from '@/components/actions/action-runner';
import { isShown, RowActions, rowSlots } from '@/components/actions/record-actions';
import { isPanelUrl } from '@/components/actions/action-trigger';
import { DataTableEmpty } from '@/components/data-table-empty';
import { DataTablePagination, paginationSummary } from '@/components/data-table-pagination';
import { DataTableTabs } from '@/components/data-table-tabs';
import { FilterIndicators } from '@/components/filters/filter-indicators';
import { AliasedIcon } from '@/components/icon';
import { TableFilters } from '@/components/filters/table-filters';
import { ColumnCell } from '@/components/columns/column-cell';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import { Input } from '@/components/ui/input';
import { Skeleton } from '@/components/ui/skeleton';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useBulkSelection } from '@/hooks/use-bulk-selection';
import { useFilterLabels } from '@/hooks/use-filter-labels';
import { useRowNavigation } from '@/hooks/use-row-navigation';
import { useTranslator } from '@/lib/i18n';
import { useIsWriting } from '@/lib/writes';

// The column manager's controls and the toolbar load apart from the list's own code, as the list shows.
const ColumnManager = lazy(() =>
    import('@/components/column-manager').then((module) => ({ default: module.ColumnManager })),
);
const DataTableBulkBar = lazy(() =>
    import('@/components/data-table-bulk-bar').then((module) => ({ default: module.DataTableBulkBar })),
);

const features = tableFeatures({
    rowSortingFeature,
    rowSelectionFeature,
    columnVisibilityFeature,
    columnOrderingFeature,
    columnSizingFeature,
});
const helper = createColumnHelper<typeof features, ResourceRecord>();

/**
 * A table that another page embeds, such as a relation manager's under a record's edit page. Its state lives in the
 * page's query string under `namespace`, as `posts[page]`, its visits reload the page's prop `prop` alone, and its
 * rows link nowhere: their actions run under `recordUrl`, through `runnerFor`'s runner, which also renders their
 * modal. Its selection's actions run under `url`, through `runner`.
 */
export type EmbeddedTable = {
    namespace: string;
    prop: string;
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
    /** What each of the toolbar's actions that run on no record is for the user, by name. */
    toolbarStates?: Record<string, RecordActionState>;
    query: TableQuery;
    /** How many records each tab with a badge keeps, by name, once the deferred prop arrives. */
    tabCounts?: Record<string, number> | null;
    canCreate?: boolean;
    /** Other props of the page that read the list's query, such as its widgets', which each change of it reloads. */
    queryProps?: string[];
    embedded?: EmbeddedTable;
};
type Params = Record<string, FilterValue | number | undefined>;

/** The props that change with the list's query: its records, and what they allow. */
const RECORD_PROPS = ['records', 'can', 'recordUrls', 'recordActions', 'bulkActions', 'recordVersions'];

/** The filter key under which the query carries the open tab, which the query string names `tab`. */
const TAB = 'tab';

/** The rows a list that is loading its first records shows. */
const SKELETON_ROWS = 5;

/** The selection and actions columns, which stay first and last whatever the viewer's layout. */
const SELECT = 'select';
const ACTIONS = 'actions';
/** The selection column's width in pixels, where a pinned column after it starts. */
const SELECT_WIDTH = 40;

/** The rows that a list's first render shows, which the rest follow in a render of their own (React's deferred value). */
const EAGER_ROWS = 20;
/**
 * How long, in milliseconds, the records of the table's last visit stay before their summary is announced, so that
 * quick changes, such as paging through, are read once.
 */
const ANNOUNCE_DELAY = 500;

const NO_RECORD_URLS: RecordUrls = {};
const NO_RECORD_ACTIONS: RecordActionStates = {};
const NO_STATES: RecordActionStates[string] = {};
const NO_BULK_ACTIONS: BulkActionNames = {};
const NO_RECORD_VERSIONS: RecordVersions = {};
const NO_QUERY_PROPS: string[] = [];

/**
 * The selection column's cells. A checkbox is smaller than WCAG's 24px target, so it keeps that much space clear of
 * the next cell, where a click follows the row's link.
 */
const SELECT_CELL = 'w-10 [&:has([role=checkbox])]:pe-2';

const ALIGNMENTS: Record<Alignment, string> = { start: 'text-start', center: 'text-center', end: 'text-end' };

/** A column shown from a breakpoint up is hidden below it. */
const VISIBLE_FROM: Record<Breakpoint, string> = {
    sm: 'hidden sm:table-cell',
    md: 'hidden md:table-cell',
    lg: 'hidden lg:table-cell',
    xl: 'hidden xl:table-cell',
};

export function DataTable({
    resource,
    records,
    can,
    recordUrls = NO_RECORD_URLS,
    recordActions = NO_RECORD_ACTIONS,
    bulkActions = NO_BULK_ACTIONS,
    recordVersions = NO_RECORD_VERSIONS,
    toolbarStates = NO_STATES,
    query,
    tabCounts,
    canCreate = false,
    queryProps = NO_QUERY_PROPS,
    embedded,
}: Props) {
    const { panel, auth } = usePage().props;
    const t = useTranslator();
    const base = `${panel.path}/${resource.slug}`;
    const key = (record: ResourceRecord) => recordKey(resource, record);
    const allows = (record: ResourceRecord, ability: RecordAbility) => can[key(record)]?.includes(ability) ?? false;
    // A row leads where the table's `record_url` says, or else to the record's edit page, or its View page when
    // the user may only view it. An embedded table's rows open their actions instead.
    const rowTarget = (record: ResourceRecord): RowTarget | null => {
        if (embedded) return null;
        const rowKey = key(record);
        if (Object.hasOwn(recordUrls, rowKey)) {
            const url = recordUrls[rowKey];
            return url === null || !isSafeUrl(url) ? null : { url, cacheTags: linkCacheTags(panel.path, url) };
        }
        const cacheTags = [resourceCacheTag(resource.slug), recordCacheTag(resource.slug, rowKey)];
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
    const [search, setSearch] = useState(query.search ?? '');
    // The search the list was last visited with, which the input follows when a visit changes it.
    const searched = useRef(query.search ?? '');
    const [loading, setLoading] = useState(false);
    const { [TAB]: tabValue, ...filters } = query.filters;
    const tabs = resource.table.tabs ?? [];
    const tab = typeof tabValue === 'string' ? tabValue : tabs[0]?.name;
    const optionsUrl = base;
    const labels = useFilterLabels(resource.table.filters, filters, optionsUrl);
    const schemaColumns = useMemo(
        () => new Map(resource.table.columns.map((column) => [column.name, column])),
        [resource.table.columns],
    );
    const selection = useBulkSelection(query);
    const tableElement = useRef<HTMLTableElement>(null);
    const listRunner = useActionRunner(resource.slug, base, embedded ? undefined : resource.table.recordActions);
    const runnerFor = (record: ResourceRecord) => embedded?.runnerFor(record) ?? listRunner;

    // The viewer's layout of the table, which the browser keeps per user, panel and resource (D22), over the table's
    // own, with its density.
    const layoutKey = userStorageKey('layout', auth.user?.id, `${base}${embedded ? `:${embedded.namespace}` : ''}`);
    const density = resource.table.density ?? undefined;
    const tableLayout = useMemo(
        () => defaultLayout(resource.table.columns, density),
        [resource.table.columns, density],
    );
    const [layout, setLayout] = useState(() => readLayout(layoutKey, resource.table.columns, density));
    useEffect(() => writeLayout(layoutKey, layout), [layoutKey, layout]);
    // The selection column stays first, then the pinned columns, which stick at the start of the table, then the
    // rest in the viewer's order. The selection column sticks with the pinned ones.
    const columnOrder = useMemo(() => {
        const rest = layout.columnOrder.filter((name) => !layout.pinned.includes(name));
        return rest.length || layout.pinned.length ? [SELECT, ...layout.pinned, ...rest] : [];
    }, [layout.columnOrder, layout.pinned]);
    const isPinned = (column: TableColumn) =>
        column.id === SELECT ? layout.pinned.length > 0 : layout.pinned.includes(column.id);

    /** The width that the column with `id` renders at, which a pinned column keeps. */
    const widthOf = (id: string) =>
        tableElement.current?.querySelector<HTMLElement>(`th[data-column="${CSS.escape(id)}"]`)?.offsetWidth;

    // The schema and `canCreate` don't change with the query; the abilities, URLs and actions belong to the records.
    // An embedded table is one prop of its page, which holds all of them.
    const visitOptions = {
        preserveState: true,
        preserveScroll: true,
        replace: true,
        only: embedded ? [embedded.prop] : [...RECORD_PROPS, 'query', ...queryProps],
        onStart: () => setLoading(true),
        onFinish: () => setLoading(false),
    };

    /**
     * The list's query string with `changes`, filtered by `next`. A list whose filters the user cleared sends an empty
     * `filter[]`, as the filters' defaults would filter it otherwise; `defaults` sends none, to filter it by them again.
     */
    const listParams = (changes: Params, next = filters, defaults = false): Params => {
        const cleared = !defaults && !Object.keys(next).length && resource.table.filters.some(hasDefault);
        const params: Params = {
            search: query.search ?? undefined,
            sort: query.sort ? `${query.descending ? '-' : ''}${query.sort}` : undefined,
            page: query.page ?? undefined,
            per_page: query.perPage ?? undefined,
            tab: tabs.length ? tab : undefined,
            ...Object.fromEntries(Object.entries(next).map(([name, value]) => [`filter[${name}]`, value])),
            ...changes,
        };
        const data = Object.fromEntries(
            Object.entries(params).filter(([, value]) => value !== undefined && value !== ''),
        );
        return cleared ? { ...data, 'filter[]': '' } : data;
    };

    // A visit of the table's own, after a search, a filter, a tab, a page or a sort, announces the summary of the
    // records it brings, which a screen reader otherwise doesn't hear of (WCAG 2.2 SC 4.1.3).
    const announcing = useRef(false);
    useEffect(() => {
        if (!announcing.current) return;
        const timer = setTimeout(() => {
            announcing.current = false;
            announce(paginationSummary(records, t));
        }, ANNOUNCE_DELAY);
        return () => clearTimeout(timer);
    }, [records]);

    /** Visits the list with `changes` to its query string, filtered by `next`, as `listParams` builds it. */
    const visit = (changes: Params, next = filters, defaults = false) => {
        announcing.current = true;
        const state = listParams(changes, next, defaults);
        if (embedded)
            router.get(withoutNamespace(embedded.namespace), namespaced(embedded.namespace, state), visitOptions);
        else router.get(base, state, visitOptions);
    };

    const changeFilter = (name: string, value: FilterValue | undefined) => {
        const next = { ...filters };
        if (value === undefined) delete next[name];
        else next[name] = value;
        visit({ page: undefined }, next);
    };

    const reset = () => {
        searched.current = '';
        setSearch('');
        visit({ search: undefined, page: undefined }, {}, true);
    };

    useEffect(() => {
        const current = query.search ?? '';
        if (current === searched.current) return;
        searched.current = current;
        setSearch(current);
    }, [query.search]);

    useEffect(() => {
        if (search === searched.current) return;
        const timer = setTimeout(() => {
            searched.current = search;
            visit({ search, page: undefined });
        }, 300);
        return () => clearTimeout(timer);
    }, [search]);

    // A list that polls reloads its records alone, so its query, and with it the selection, stays. It pauses while a
    // save is in flight, which would otherwise race it for the save's toast (see `isWriting`).
    const polling = resource.table.pollingInterval;
    const poll = usePoll(
        polling ?? 0,
        { only: embedded ? [embedded.prop] : [...RECORD_PROPS, 'tabCounts'] },
        { autoStart: !!polling },
    );
    const writing = useIsWriting();
    useEffect(() => {
        if (!polling) return;
        if (writing) poll.stop();
        else poll.start();
    }, [polling, writing]);

    // The browser remembers the user's last query of the list, which a visit from another page to the list without
    // one, such as from the sidebar or after a save or a delete, returns to (D22). A list that the browser loads by its
    // address shows what the address says. An embedded table's state is its page's, which the page's address holds,
    // and a table without query persistence forgets its query, as one that searches readers' emails must.
    const listKey = userStorageKey('list', auth.user?.id, base);
    const restored = useRef(false);
    useEffect(() => {
        if (embedded) return;
        if (resource.table.withoutQueryPersistence) return removeStorage(listKey);
        const current = window.location.search.slice(1);
        if (!restored.current) {
            restored.current = true;
            const loaded = isDocumentLoad();
            const stored = readStorage(listKey);
            if (current === '' && stored && !loaded) {
                router.visit(`${base}?${stored}`, visitOptions);
                return;
            }
        }
        writeStorage(listKey, current);
    }, [query]);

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
        [resource.table.columns, selectable, t],
    );

    const sorting: SortingState = query.sort ? [{ id: query.sort, desc: query.descending }] : [];

    const table = useTable({
        features,
        columns,
        data: records.data,
        getRowId: key,
        enableRowSelection: (row) => isSelectable(row.original),
        manualSorting: true,
        enableMultiSort: false,
        // With a default sort, a list the user stops sorting is sorted by default again, so the toggle only
        // flips the direction.
        enableSortingRemoval: !resource.table.defaultSort,
        state: {
            sorting,
            columnVisibility: layout.columnVisibility,
            columnOrder,
            columnSizing: layout.columnSizing,
            rowSelection: selection.rowSelection,
        },
        onSortingChange: (updater) => {
            const [next] = functionalUpdate(updater, sorting);
            visit({ sort: next ? `${next.desc ? '-' : ''}${next.id}` : undefined, page: undefined });
        },
        onColumnVisibilityChange: (updater) =>
            setLayout((current) => ({
                ...current,
                columnVisibility: functionalUpdate(updater, current.columnVisibility),
            })),
        onColumnSizingChange: (updater) =>
            setLayout((current) => ({ ...current, columnSizing: functionalUpdate(updater, current.columnSizing) })),
        onRowSelectionChange: selection.onRowSelectionChange,
    });

    // A long page shows its first rows at once, and the rest in a render of their own that doesn't hold the first paint.
    const settled = useDeferredValue(true, false);
    const rows = table.getRowModel().rows;
    const shownRows = settled ? rows : rows.slice(0, EAGER_ROWS);
    const navigation = useRowNavigation({
        count: shownRows.length,
        onToggle: (index) => {
            const row = shownRows[index];
            if (row?.getCanSelect()) row.toggleSelected();
        },
    });

    /** The width that a column keeps whatever its content: the viewer's, or its own once pinned. */
    const fixedWidth = (column: TableColumn) =>
        isPinned(column) || layout.columnSizing[column.id] !== undefined ? column.getSize() : undefined;
    const cellStyle = (column: TableColumn): CSSProperties | undefined => {
        const width = fixedWidth(column);
        if (width === undefined) {
            const own = schemaColumns.get(column.id)?.width;
            return own ? { width: own } : undefined;
        }
        // The pinned columns come first, so the columns before one are the pinned ones before it.
        return { width, minWidth: width, insetInlineStart: isPinned(column) ? column.getStart() : undefined };
    };
    const lastPinned = table.getVisibleLeafColumns().filter(isPinned).at(-1)?.id;
    /** A pinned column's cells stay at the start as the rest scroll under them, on a surface of their own. */
    const pinnedClassName = (column: TableColumn, surface: string) =>
        isPinned(column) && cn('sticky z-1', surface, column.id === lastPinned && 'border-e');
    const cellClassName = (column: TableColumn) =>
        column.id === ACTIONS
            ? 'w-px text-end whitespace-nowrap'
            : column.id === SELECT
              ? SELECT_CELL
              : columnClassName(schemaColumns.get(column.id));

    // The rows' actions take the same slots on every row, which a slot keeps that any row of the page fills. Edit and
    // View only show inline where no row opens its record, as in a table `without_record_url`.
    const rowsOpenRecords = records.data.some((record) => rowTarget(record) !== null);
    const slots = useMemo(
        () => rowSlots(resource.table.recordActions, rowsOpenRecords),
        [resource.table.recordActions, rowsOpenRecords],
    );
    const fills = (item: ActionItem | undefined) =>
        !!item && records.data.some((record) => isShown(item, recordActions[key(record)] ?? NO_STATES));
    const reserved = { primary: fills(slots.primary), menu: fills(slots.menu) };
    const selected = Object.keys(selection.rowSelection).filter((id) => selection.rowSelection[id]);
    const shownColumns = table.getVisibleLeafColumns().flatMap((column) => schemaColumns.get(column.id) ?? []);
    const rowsContext: RowsContextValue = {
        target: rowTarget,
        linkColumn: rowLinkColumn(shownColumns, resource.recordTitleAttribute),
        panelPath: panel.path,
        actions: (record) => (
            <RowActions
                items={resource.table.recordActions}
                states={recordActions[key(record)] ?? NO_STATES}
                resource={resource}
                record={record}
                recordUrl={embedded?.recordUrl(record) ?? recordUrl(base, resource, record)}
                runner={runnerFor(record)}
                view="link"
                slots={slots}
                reserved={reserved}
                selected={selected}
            />
        ),
    };

    const narrowed = !!query.search || Object.keys(filters).length > 0;
    const visibleColumns = table.getVisibleLeafColumns().length;

    const list = (
        <>
            <div className="flex flex-wrap items-center gap-2">
                {resource.table.searchable && (
                    <div className="relative w-full max-w-sm">
                        <AliasedIcon
                            alias="tablesSearchField"
                            fallback={SearchIcon}
                            className="absolute start-2.5 top-1/2 size-4 -translate-y-1/2 text-muted-foreground"
                        />
                        <Input
                            value={search}
                            onValueChange={setSearch}
                            placeholder={t('table.search')}
                            aria-label={t('table.search')}
                            maxLength={1000}
                            className="ps-8"
                        />
                    </div>
                )}
                <TableFilters
                    filters={resource.table.filters}
                    layout={resource.table.filtersLayout}
                    values={filters}
                    labels={labels}
                    optionsUrl={optionsUrl}
                    onChange={changeFilter}
                    onReset={reset}
                />
                {/* The column manager shows once there is a column to show or hide. */}
                {resource.table.columns.some((column) => column.toggleable) && (
                    <Suspense
                        fallback={
                            <Button variant="outline" className="ms-auto">
                                <Columns3Icon />
                                {t('table.columns')}
                            </Button>
                        }
                    >
                        <ColumnManager
                            className="ms-auto"
                            columns={resource.table.columns}
                            layout={layout}
                            defaultLayout={tableLayout}
                            managerLayout={resource.table.columnManagerLayout ?? undefined}
                            managerColumns={resource.table.columnManagerColumns ?? undefined}
                            measure={widthOf}
                            onApply={setLayout}
                        />
                    </Suspense>
                )}
            </div>

            <FilterIndicators
                filters={resource.table.filters}
                values={filters}
                labels={labels}
                onRemove={(name) => changeFilter(name, undefined)}
                onReset={reset}
            />

            {/* Rendered on every page, since a selection made on another page outlives this one's rows. */}
            {(resource.table.toolbarActions.length > 0 || resource.table.selectable) && (
                <Suspense>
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
                        onDeselected={() => tableElement.current?.caption?.focus()}
                    />
                </Suspense>
            )}

            <div data-density={layout.density} className="overflow-hidden rounded-lg border">
                <Table ref={tableElement} aria-busy={loading}>
                    {/* Named for assistive technology, and where the focus lands when no row is left to take it. */}
                    <caption tabIndex={-1} className="sr-only">
                        {resource.navigationLabel}
                    </caption>
                    <TableHeader className="sticky top-0 z-10 bg-muted">
                        {table.getHeaderGroups().map((group) => (
                            <TableRow key={group.id}>
                                {group.headers.map((header) => {
                                    const column = schemaColumns.get(header.column.id);
                                    const content = header.isPlaceholder ? null : header.column.getCanSort() ? (
                                        <Button
                                            variant="ghost"
                                            size="sm"
                                            className={column?.alignment === 'end' ? '-me-2' : '-ms-2'}
                                            onClick={header.column.getToggleSortingHandler()}
                                        >
                                            <table.FlexRender header={header} />
                                            <SortIcon direction={header.column.getIsSorted()} />
                                        </Button>
                                    ) : (
                                        <table.FlexRender header={header} />
                                    );
                                    return (
                                        <TableHead
                                            key={header.id}
                                            data-column={column ? header.column.id : undefined}
                                            className={cn(
                                                header.column.id === SELECT ? SELECT_CELL : columnClassName(column),
                                                pinnedClassName(header.column, 'bg-muted'),
                                            )}
                                            style={cellStyle(header.column)}
                                            aria-sort={
                                                header.column.getCanSort()
                                                    ? ariaSort(header.column.getIsSorted())
                                                    : undefined
                                            }
                                        >
                                            <Fixed width={column && fixedWidth(header.column)}>
                                                {content}
                                                {column?.headerTooltip && <HeaderTooltip text={column.headerTooltip} />}
                                            </Fixed>
                                        </TableHead>
                                    );
                                })}
                            </TableRow>
                        ))}
                    </TableHeader>
                    {/* While a visit loads the next records, the rows stay, dimmed, rather than jump to placeholders. */}
                    <TableBody
                        className={cn(loading && 'opacity-60 transition-opacity duration-(--duration-fast)')}
                        onKeyDown={navigation.onKeyDown}
                    >
                        <RowsContext value={rowsContext}>
                            {rows.length ? (
                                shownRows.map((row, index) => (
                                    // The row whose link was followed shows as chosen while its page loads. The row
                                    // takes the focus, which the arrow keys move along the rows.
                                    <TableRow
                                        key={row.id}
                                        data-record-row=""
                                        {...navigation.rowProps(index)}
                                        onMouseDown={forwardToRowLink}
                                        onMouseUp={forwardToRowLink}
                                        onClick={forwardToRowLink}
                                        className="group/row outline-none focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-ring has-[[data-loading]]:bg-primary-subtle has-[[data-row-link]]:cursor-pointer"
                                    >
                                        {row.getVisibleCells().map((cell) => (
                                            <TableCell
                                                key={cell.id}
                                                data-column={
                                                    schemaColumns.has(cell.column.id) ? cell.column.id : undefined
                                                }
                                                className={cn(
                                                    cellClassName(cell.column),
                                                    pinnedClassName(cell.column, PINNED_CELL),
                                                )}
                                                style={cellStyle(cell.column)}
                                            >
                                                <Fixed
                                                    width={
                                                        schemaColumns.has(cell.column.id)
                                                            ? fixedWidth(cell.column)
                                                            : undefined
                                                    }
                                                >
                                                    <table.FlexRender cell={cell} />
                                                </Fixed>
                                            </TableCell>
                                        ))}
                                    </TableRow>
                                ))
                            ) : loading ? (
                                <SkeletonRows
                                    rows={SKELETON_ROWS}
                                    columns={visibleColumns}
                                    label={t('table.loading', { label: resource.pluralModelLabel })}
                                />
                            ) : (
                                <TableRow className="hover:bg-transparent">
                                    <TableCell colSpan={visibleColumns} className="whitespace-normal">
                                        <DataTableEmpty
                                            resource={resource}
                                            narrowed={narrowed}
                                            createUrl={canCreate && !embedded ? `${base}/create` : null}
                                            onReset={reset}
                                        />
                                    </TableCell>
                                </TableRow>
                            )}
                        </RowsContext>
                    </TableBody>
                </Table>
            </div>

            <DataTablePagination records={records} options={resource.table.paginationPageOptions} onChange={visit} />
        </>
    );

    return (
        <div data-halogen-table="" className="flex flex-col gap-4">
            {tabs.length > 0 && tab !== undefined ? (
                <DataTableTabs
                    tabs={tabs}
                    value={tab}
                    counts={tabCounts ?? undefined}
                    label={resource.navigationLabel}
                    onChange={(name) => visit({ tab: name, page: undefined })}
                >
                    {list}
                </DataTableTabs>
            ) : (
                list
            )}
            {!embedded && listRunner.modal}
        </div>
    );
}

/** A column of the table, with its features. */
type TableColumn = TanStackColumn<typeof features, ResourceRecord, unknown>;

/** The surface of a pinned body cell, which covers the cells that scroll under it, and follows its row's states. */
const PINNED_CELL = 'bg-background group-hover/row:bg-inset group-has-[[data-loading]]/row:bg-primary-subtle';

/** What a row's cells need beyond their column and record, which changes with each visit while the columns don't. */
type RowsContextValue = {
    target: (record: ResourceRecord) => RowTarget | null;
    /** The column whose cells hold their rows' links (see `rowLinkColumn`). */
    linkColumn: string | undefined;
    actions: (record: ResourceRecord) => ReactNode;
    panelPath: string;
};
const RowsContext = createContext<RowsContextValue | null>(null);

/**
 * A cell of a schema column, which holds the link to its row's page in the row's link column. The row takes the focus,
 * and Enter on it follows the link, as a click elsewhere in the row does.
 */
function DataCell({ column, value, record }: { column: Column; value: unknown; record: ResourceRecord }) {
    const rows = use(RowsContext)!;
    const target = rows.target(record);
    const link =
        target && column.name === rows.linkColumn
            ? (content: ReactNode) => (
                  <RowLink target={target} panelPath={rows.panelPath}>
                      {content}
                  </RowLink>
              )
            : undefined;
    return <ColumnCell column={column} value={value} record={record} link={link} />;
}

function ActionsCell({ record }: { record: ResourceRecord }) {
    return use(RowsContext)!.actions(record);
}

type SelectableTable = {
    getIsAllPageRowsSelected: () => boolean;
    getIsSomePageRowsSelected: () => boolean;
    toggleAllPageRowsSelected: (value?: boolean) => void;
};
type SelectableRow = { getIsSelected: () => boolean; toggleSelected: (value?: boolean) => void };

function SelectPageCheckbox({ table }: { table: SelectableTable }) {
    const t = useTranslator();
    const all = table.getIsAllPageRowsSelected();
    return (
        <Checkbox
            aria-label={t('table.selection.select_page')}
            checked={all || (table.getIsSomePageRowsSelected() && 'indeterminate')}
            onCheckedChange={(checked) => table.toggleAllPageRowsSelected(checked === true)}
        />
    );
}

function SelectRowCheckbox({ row }: { row: SelectableRow }) {
    const t = useTranslator();
    return (
        <Checkbox
            aria-label={t('table.selection.select_row')}
            checked={row.getIsSelected()}
            onCheckedChange={(checked) => row.toggleSelected(checked === true)}
        />
    );
}

/** The horizontal padding of a cell, which a column's fixed width includes. */
const CELL_PADDING = 24;

/** A cell grows to fit its content, so the content of a column of a fixed width is cut at that width. */
function Fixed({ width, children }: { width: number | undefined; children: ReactNode }) {
    if (width === undefined) return children;
    return (
        <div className="truncate" style={{ maxWidth: width - CELL_PADDING }}>
            {children}
        </div>
    );
}

/** Rows of placeholders in the place of the records, while a visit loads the list's next ones. */
function SkeletonRows({ rows, columns, label }: { rows: number; columns: number; label: string }) {
    return Array.from({ length: rows }, (_, row) => (
        <TableRow key={row} aria-hidden={row > 0 ? true : undefined} className="hover:bg-transparent">
            {Array.from({ length: columns }, (_, column) => (
                <TableCell key={column}>
                    <Skeleton className="h-4 w-full max-w-48" />
                    {row === 0 && column === 0 && <span className="sr-only">{label}</span>}
                </TableCell>
            ))}
        </TableRow>
    ));
}

/** The page's address without the query string keys of the table under `namespace`, which a visit then sets. */
function withoutNamespace(namespace: string) {
    const url = new URL(window.location.href);
    const kept = new URLSearchParams([...url.searchParams].filter(([key]) => !key.startsWith(`${namespace}[`)));
    const query = kept.toString();
    return query ? `${url.pathname}?${query}` : url.pathname;
}

/** A table's query string keys under `namespace`: `page` is `posts[page]`, and `filter[status]` `posts[filter][status]`. */
function namespaced(namespace: string, params: Params) {
    return Object.fromEntries(
        Object.entries(params).map(([key, value]) => {
            const bracket = key.indexOf('[');
            const [name, rest] = bracket < 0 ? [key, ''] : [key.slice(0, bracket), key.slice(bracket)];
            return [`${namespace}[${name}]${rest}`, value];
        }),
    );
}

/** Whether a filter filters the list while its query string sets no filter. */
function hasDefault(filter: Filter) {
    return filter.default !== undefined;
}

/** Whether no list has rendered since the browser loaded the document. */
let firstList = true;

/**
 * Whether the list renders as the page that the browser loaded, rather than after a visit from another page. Only
 * the first list that renders after the load can be.
 */
function isDocumentLoad() {
    const [load] = performance.getEntriesByType('navigation');
    const loaded = firstList && load?.name === window.location.href;
    firstList = false;
    return loaded;
}

/** The classes of a column's header and cells: its alignment, and from which breakpoint it shows. */
function columnClassName(column: Column | undefined) {
    if (!column) return undefined;
    return cn(column.alignment && ALIGNMENTS[column.alignment], column.visibleFrom && VISIBLE_FROM[column.visibleFrom]);
}

/**
 * The header's explanation, which names its help button. It shows on hover and focus, and a press opens and closes it,
 * as on a touch screen, which has no hover (UI SDK's toggleable tooltip).
 */
function HeaderTooltip({ text }: { text: string }) {
    return (
        <Tooltip toggleable type="label">
            <TooltipTrigger className="ms-1 inline-flex rounded-sm align-middle text-muted-foreground hover:text-foreground focus-visible:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring">
                <CircleHelpIcon className="size-3.5" aria-hidden />
            </TooltipTrigger>
            <TooltipContent>{text}</TooltipContent>
        </Tooltip>
    );
}

function ariaSort(direction: false | 'asc' | 'desc') {
    if (direction === 'asc') return 'ascending';
    if (direction === 'desc') return 'descending';
    return 'none';
}

/**
 * Whether a cell may be a link: one with its own button, such as a copyable text's or the trigger of a text's tooltip,
 * can't hold one.
 */
function isLinkable(column: Column) {
    return column.copyable !== true && !column.tooltip;
}

/**
 * The column whose cells hold their rows' links, of the `columns` that the table shows, so that a screen reader names
 * each row's one link after its record: the record's title column, or else the first text column, or else the first
 * column, of those that show on every screen and may hold a link.
 */
function rowLinkColumn(columns: Column[], titleAttribute: string | null | undefined) {
    const linkable = columns.filter(isLinkable);
    const everywhere = linkable.filter((column) => !column.visibleFrom);
    return (
        everywhere.find((column) => column.name === titleAttribute) ??
        everywhere.find((column) => column.component === 'TextColumn') ??
        everywhere[0] ??
        linkable[0]
    )?.name;
}

/** What a cell holds that a click works on, rather than following the row's link. */
const CONTROLS = 'a[href], button, input, select, textarea, label, [role=button], [role=checkbox], [tabindex]';

/**
 * A press, its release or a click elsewhere in a row's cells goes to the row's link, with its modifier keys, so that
 * the whole row is a target for a pointer while assistive technology lists one link (Inclusive Components' redundant
 * click): the press prefetches the link's page, and the release follows an Inertia link, as Inertia's `prefetch="click"`
 * visits on mouseup, while the click follows a plain one. A control of the cell's own, and a release or a click that
 * ends a selection of the row's text, keep theirs.
 */
function forwardToRowLink(event: ReactMouseEvent<HTMLTableRowElement>) {
    const row = event.currentTarget;
    const target = event.target as Element;
    const cell = target.closest('td[data-column]');
    const control = target.closest(CONTROLS);
    if (!cell || !row.contains(cell) || (control && cell.contains(control))) return;
    if (event.type !== 'mousedown' && document.getSelection()?.isCollapsed === false) return;
    row.querySelector('a[data-row-link]')?.dispatchEvent(new MouseEvent(event.type, event.nativeEvent));
}

/** Where a row leads, and the cache tags of its prefetch. */
type RowTarget = { url: string; cacheTags: string[] };

type RowLinkProps = {
    target: RowTarget;
    panelPath: string;
    children: ReactNode;
};

/**
 * What names the record in a cell, as the link to its row's URL, out of the tab order, since the row takes the focus. A
 * URL into the panel is an Inertia link that prefetches on mousedown, which a pointer sweeping across the rows never
 * starts; any other is a plain link, since it may lead to a page that isn't Inertia's.
 */
function RowLink({ target, panelPath, children }: RowLinkProps) {
    if (!isPanelUrl(target.url, panelPath))
        return (
            <a href={target.url} tabIndex={-1} data-row-link="">
                {children}
            </a>
        );
    return (
        <Link href={target.url} prefetch="click" cacheTags={target.cacheTags} tabIndex={-1} data-row-link="">
            {children}
        </Link>
    );
}

function SortIcon({ direction }: { direction: false | 'asc' | 'desc' }) {
    if (direction === 'asc') return <ArrowUpIcon />;
    if (direction === 'desc') return <ArrowDownIcon />;
    return <ArrowUpDownIcon className="text-muted-foreground" />;
}
