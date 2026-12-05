import { Link, router, usePage, usePoll } from '@inertiajs/react';
import { cn } from 'cn';
import {
    columnVisibilityFeature,
    createColumnHelper,
    functionalUpdate,
    rowPaginationFeature,
    rowSelectionFeature,
    rowSortingFeature,
    tableFeatures,
    useTable,
    type ColumnVisibilityState,
    type PaginationState,
    type SortingState,
} from '@tanstack/react-table';
import {
    ArrowDownIcon,
    ArrowUpDownIcon,
    ArrowUpIcon,
    CircleHelpIcon,
    Columns3Icon,
    DownloadIcon,
    SearchIcon,
    UploadIcon,
} from 'lucide-react';
import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { useActionRunner, type ActionRunner } from '@/components/actions/action-runner';
import { RecordActions } from '@/components/actions/record-actions';
import { isPanelUrl } from '@/components/actions/action-trigger';
import { DataTableEmpty } from '@/components/data-table-empty';
import {
    DataTablePagination,
    isCursorPaginator,
    paginationSummary,
    recordsTotal,
} from '@/components/data-table-pagination';
import { DataTableTabs } from '@/components/data-table-tabs';
import { FilterIndicators } from '@/components/filters/filter-indicators';
import { AliasedIcon } from '@/components/icon';
import { ImportDialog } from '@/components/import-dialog';
import { announce } from '@/components/live-region';
import { TableFilters } from '@/components/filters/table-filters';
import { ColumnCell } from '@/components/columns/column-cell';
import { DataTableBulkBar, SelectPageCheckbox, SelectRowCheckbox } from '@/components/data-table-bulk-bar';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuCheckboxItem,
    DropdownMenuContent,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Input } from '@/components/ui/input';
import { Skeleton } from '@/components/ui/skeleton';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useBulkSelection } from '@/hooks/use-bulk-selection';
import { useFilterLabels } from '@/hooks/use-filter-labels';
import { linkCacheTags, recordCacheTag, resourceCacheTag } from '@/lib/cache-tags';
import { useTranslator } from '@/lib/i18n';
import { useIsWriting } from '@/lib/writes';
import { recordKey, recordUrl } from '@/lib/record';
import { isSafeUrl } from '@/lib/url';
import type {
    Alignment,
    Breakpoint,
    BulkActionNames,
    Column,
    Filter,
    FilterValue,
    RecordAbilities,
    RecordAbility,
    RecordActionStates,
    RecordUrls,
    Records,
    Resource,
    ResourceRecord,
    TableQuery,
} from '@/types';

const features = tableFeatures({
    rowSortingFeature,
    rowPaginationFeature,
    rowSelectionFeature,
    columnVisibilityFeature,
});
const helper = createColumnHelper<typeof features, ResourceRecord>();

/**
 * A table that another page embeds, such as a relation manager's under a record's edit page. Its state lives in the
 * page's query string under `namespace`, as `posts[page]`, its visits reload the page's prop `prop` alone, and its
 * rows link nowhere: their actions run under `recordUrl`, through `runnerFor`'s runner, which also renders their
 * modal.
 */
export type EmbeddedTable = {
    namespace: string;
    prop: string;
    recordUrl: (record: ResourceRecord) => string;
    runnerFor: (record: ResourceRecord) => ActionRunner;
};

type Props = {
    resource: Resource;
    records: Records;
    can: RecordAbilities;
    recordUrls?: RecordUrls;
    recordActions?: RecordActionStates;
    bulkActions?: BulkActionNames;
    query: TableQuery;
    /** How many records each tab with a badge keeps, by name, once the deferred prop arrives. */
    tabCounts?: Record<string, number> | null;
    canCreate?: boolean;
    /** Other props of the page that read the list's query, such as its widgets', which each change of it reloads. */
    queryProps?: string[];
    embedded?: EmbeddedTable;
};
type Params = Record<string, FilterValue | number | undefined>;

/** `params` as a query string, with a list's values under `key[]`, as the server reads a repeated filter. */
function queryString(params: Params): string {
    const search = new URLSearchParams();
    for (const [key, value] of Object.entries(params)) {
        if (Array.isArray(value)) for (const item of value) search.append(`${key}[]`, item);
        else if (value !== undefined) search.append(key, String(value));
    }
    return search.toString();
}

/** The props that change with the list's query: its records, and what they allow. */
const RECORD_PROPS = ['records', 'can', 'recordUrls', 'recordActions', 'bulkActions'];

/** The filter key under which the query carries the open tab, which the query string names `tab`. */
const TAB = 'tab';

/** The rows a list that is loading its first records shows. */
const SKELETON_ROWS = 5;

/** Prefetching on hover costs a request per row the pointer crosses, so a long page prefetches on mousedown only. */
const HOVER_PREFETCH_MAX_ROWS = 50;
/**
 * How long, in milliseconds, the records of the table's last visit stay before their summary is announced, so that
 * quick changes, such as paging through, are read once.
 */
const ANNOUNCE_DELAY = 500;

const NO_RECORD_URLS: RecordUrls = {};
const NO_RECORD_ACTIONS: RecordActionStates = {};
const NO_STATES: RecordActionStates[string] = {};
const NO_BULK_ACTIONS: BulkActionNames = {};
const NO_QUERY_PROPS: string[] = [];

/**
 * The selection column's cells. A checkbox is smaller than WCAG's 24px target, so it keeps that much space clear of
 * the row's link, which reaches into the next cell's padding.
 */
const SELECT_CELL = 'w-10 [&:has([role=checkbox])]:pr-2';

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
    query,
    tabCounts,
    canCreate = false,
    queryProps = NO_QUERY_PROPS,
    embedded,
}: Props) {
    const { panel } = usePage().props;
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
    const linkedColumns = resource.table.columns.filter(isLinkable).map((column) => column.name);
    const prefetch = records.per_page > HOVER_PREFETCH_MAX_ROWS ? 'click' : true;
    // A record can be selected when it allows one of the table's bulk actions.
    const isSelectable = (record: ResourceRecord) => Object.hasOwn(bulkActions, key(record));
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
    const visibilityKey = `halogen:columns:${panel.path}/${resource.slug}${embedded ? `:${embedded.namespace}` : ''}`;
    const [columnVisibility, setColumnVisibility] = useState(() =>
        storedVisibility(visibilityKey, resource.table.columns),
    );
    const schemaColumns = new Map(resource.table.columns.map((column) => [column.name, column]));
    const selection = useBulkSelection(query);
    const tableElement = useRef<HTMLTableElement>(null);
    const listRunner = useActionRunner(resource.slug, base);
    const runnerFor = (record: ResourceRecord) => embedded?.runnerFor(record) ?? listRunner;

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
    // save is in flight, which would otherwise race it for the save's toast (see `lib/writes`).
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

    // The browser remembers the list's last query, which a visit from another page to the list without one, such as
    // from the sidebar or after a save or a delete, returns to (D22). A list that the browser loads by its address
    // shows what the address says. An embedded table's state is its page's, which the page's address holds.
    const listKey = `halogen:list:${panel.path}/${resource.slug}`;
    const restored = useRef(false);
    useEffect(() => {
        if (embedded) return;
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

    const columns = useMemo(
        () =>
            helper.columns([
                ...(selectable
                    ? [
                          helper.display({
                              id: 'select',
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
                        cell: (info) => {
                            const content = (
                                <ColumnCell column={column} value={info.getValue()} record={info.row.original} />
                            );
                            const target = rowTarget(info.row.original);
                            if (!target || !isLinkable(column)) return content;
                            // Each cell links, so that the whole row is a target, but only the first takes the focus.
                            const first = info.table
                                .getVisibleLeafColumns()
                                .find((visible) => linkedColumns.includes(visible.id));
                            return (
                                <RowLink
                                    target={target}
                                    panelPath={panel.path}
                                    prefetch={prefetch}
                                    focusable={first?.id === column.name}
                                >
                                    {content}
                                </RowLink>
                            );
                        },
                    }),
                ),
                helper.display({
                    id: 'actions',
                    header: () => <span className="sr-only">{t('table.actions.label')}</span>,
                    enableHiding: false,
                    cell: ({ row }) => (
                        <RecordActions
                            items={resource.table.recordActions}
                            states={recordActions[key(row.original)] ?? NO_STATES}
                            resource={resource}
                            record={row.original}
                            recordUrl={embedded?.recordUrl(row.original) ?? recordUrl(base, resource, row.original)}
                            runner={runnerFor(row.original)}
                            view="link"
                        />
                    ),
                }),
            ]),
        [resource, base, can, recordUrls, recordActions, listRunner.running, embedded, selectable, prefetch, t],
    );

    const sorting: SortingState = query.sort ? [{ id: query.sort, desc: query.descending }] : [];
    const pagination: PaginationState = {
        pageIndex: isCursorPaginator(records) ? 0 : records.current_page - 1,
        pageSize: records.per_page,
    };

    const table = useTable({
        features,
        columns,
        data: records.data,
        getRowId: key,
        enableRowSelection: (row) => isSelectable(row.original),
        manualSorting: true,
        manualPagination: true,
        enableMultiSort: false,
        // With a default sort, a list the user stops sorting is sorted by default again, so the toggle only
        // flips the direction.
        enableSortingRemoval: !resource.table.defaultSort,
        rowCount: recordsTotal(records) ?? undefined,
        state: { sorting, pagination, columnVisibility, rowSelection: selection.rowSelection },
        onSortingChange: (updater) => {
            const [next] = functionalUpdate(updater, sorting);
            visit({ sort: next ? `${next.desc ? '-' : ''}${next.id}` : undefined, page: undefined });
        },
        onPaginationChange: (updater) => {
            const next = functionalUpdate(updater, pagination);
            visit({ page: next.pageIndex + 1, per_page: next.pageSize });
        },
        onColumnVisibilityChange: (updater) => {
            const next = functionalUpdate(updater, columnVisibility);
            setColumnVisibility(next);
            storeVisibility(visibilityKey, next);
        },
        onRowSelectionChange: selection.onRowSelectionChange,
    });

    const narrowed = !!query.search || Object.keys(filters).length > 0;
    const visibleColumns = table.getVisibleLeafColumns().length;
    const exportable = resource.table.exportable && !embedded;
    // A write, so that no cross-site page can start one. The export holds every record that the list's search, filters,
    // tab and sort select, rather than its page. The server sends the browser to a one-time link that downloads the file
    // and leaves the list as it is, or back to the list with a toast when the export is queued or refused.
    const startExport = () =>
        router.post(
            `${base}/exports`,
            { query: queryString(listParams({ page: undefined, per_page: undefined })) },
            { preserveScroll: true, preserveState: true },
        );
    const importer = embedded ? undefined : (resource.table.importer ?? undefined);
    const [importing, setImporting] = useState(false);

    return (
        <div data-halogen-table="" className="flex flex-col gap-4">
            {tabs.length > 0 && tab !== undefined && (
                <DataTableTabs
                    tabs={tabs}
                    value={tab}
                    counts={tabCounts ?? undefined}
                    label={resource.navigationLabel}
                    onChange={(name) => visit({ tab: name, page: undefined })}
                />
            )}
            <div className="flex flex-wrap items-center gap-2">
                {resource.table.searchable && (
                    <div className="relative w-full max-w-sm">
                        <AliasedIcon
                            alias="tablesSearchField"
                            fallback={SearchIcon}
                            className="absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground"
                        />
                        <Input
                            value={search}
                            onChange={(e) => setSearch(e.target.value)}
                            placeholder={t('table.search')}
                            aria-label={t('table.search')}
                            maxLength={1000}
                            className="pl-8"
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
                {importer && (
                    <Button variant="outline" className="ml-auto" onClick={() => setImporting(true)}>
                        <UploadIcon />
                        {t('table.import')}
                    </Button>
                )}
                {exportable && (
                    <Button
                        variant="outline"
                        className={cn(!importer && 'ml-auto')}
                        disabled={writing}
                        onClick={startExport}
                    >
                        <DownloadIcon />
                        {t('table.export')}
                    </Button>
                )}
                {importer && (
                    <ImportDialog
                        importer={importer}
                        url={`${base}/import`}
                        slug={resource.slug}
                        label={resource.pluralModelLabel}
                        open={importing}
                        onOpenChange={setImporting}
                    />
                )}
                <DropdownMenu>
                    <DropdownMenuTrigger
                        render={<Button variant="outline" className={cn(!exportable && !importer && 'ml-auto')} />}
                    >
                        <Columns3Icon />
                        {t('table.columns')}
                    </DropdownMenuTrigger>
                    <DropdownMenuContent align="end">
                        {table
                            .getAllLeafColumns()
                            .filter((column) => column.getCanHide())
                            .map((column) => (
                                <DropdownMenuCheckboxItem
                                    key={column.id}
                                    checked={column.getIsVisible()}
                                    onCheckedChange={(value) => column.toggleVisibility(!!value)}
                                >
                                    {String(column.columnDef.header)}
                                </DropdownMenuCheckboxItem>
                            ))}
                    </DropdownMenuContent>
                </DropdownMenu>
            </div>

            <FilterIndicators
                filters={resource.table.filters}
                values={filters}
                labels={labels}
                onRemove={(name) => changeFilter(name, undefined)}
                onReset={reset}
            />

            {/* Rendered on every page, since a selection made on another page outlives this one's rows. */}
            <DataTableBulkBar
                table={table}
                selection={selection}
                resource={resource}
                records={records}
                query={query}
                base={base}
                runner={listRunner}
                onDeselected={() => tableElement.current?.caption?.focus()}
            />

            <div className="overflow-hidden rounded-lg border">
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
                                    return (
                                        <TableHead
                                            key={header.id}
                                            className={
                                                header.column.id === 'select' ? SELECT_CELL : columnClassName(column)
                                            }
                                            style={column?.width ? { width: column.width } : undefined}
                                            aria-sort={
                                                header.column.getCanSort()
                                                    ? ariaSort(header.column.getIsSorted())
                                                    : undefined
                                            }
                                        >
                                            {header.isPlaceholder ? null : header.column.getCanSort() ? (
                                                <Button
                                                    variant="ghost"
                                                    size="sm"
                                                    className={column?.alignment === 'end' ? '-mr-2' : '-ml-2'}
                                                    onClick={header.column.getToggleSortingHandler()}
                                                >
                                                    <table.FlexRender header={header} />
                                                    <SortIcon direction={header.column.getIsSorted()} />
                                                </Button>
                                            ) : (
                                                <table.FlexRender header={header} />
                                            )}
                                            {column?.headerTooltip && <HeaderTooltip text={column.headerTooltip} />}
                                        </TableHead>
                                    );
                                })}
                            </TableRow>
                        ))}
                    </TableHeader>
                    <TableBody>
                        {loading ? (
                            <SkeletonRows
                                rows={records.data.length || SKELETON_ROWS}
                                columns={visibleColumns}
                                label={t('table.loading', { label: resource.pluralModelLabel })}
                            />
                        ) : table.getRowModel().rows.length ? (
                            table.getRowModel().rows.map((row) => (
                                <TableRow key={row.id} data-record-row="">
                                    {row.getVisibleCells().map((cell) => (
                                        <TableCell
                                            key={cell.id}
                                            className={
                                                cell.column.id === 'actions'
                                                    ? 'w-px text-right whitespace-nowrap'
                                                    : cell.column.id === 'select'
                                                      ? SELECT_CELL
                                                      : columnClassName(schemaColumns.get(cell.column.id))
                                            }
                                        >
                                            <table.FlexRender cell={cell} />
                                        </TableCell>
                                    ))}
                                </TableRow>
                            ))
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
                    </TableBody>
                </Table>
            </div>

            <DataTablePagination records={records} options={resource.table.paginationPageOptions} onChange={visit} />

            {!embedded && listRunner.modal}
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

/** The query string that the browser remembers for a list, which storage may not offer, as in a private window. */
function readStorage(key: string) {
    try {
        return localStorage.getItem(key);
    } catch {
        return null;
    }
}

function writeStorage(key: string, value: string) {
    try {
        localStorage.setItem(key, value);
    } catch {
        // The list then opens without its last query.
    }
}

/** The classes of a column's header and cells: its alignment, and from which breakpoint it shows. */
function columnClassName(column: Column | undefined) {
    if (!column) return undefined;
    return cn(column.alignment && ALIGNMENTS[column.alignment], column.visibleFrom && VISIBLE_FROM[column.visibleFrom]);
}

function HeaderTooltip({ text }: { text: string }) {
    return (
        <Tooltip>
            <TooltipTrigger
                aria-label={text}
                className="ml-1 inline-flex rounded-sm align-middle text-muted-foreground hover:text-foreground focus-visible:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring"
            >
                <CircleHelpIcon className="size-3.5" />
            </TooltipTrigger>
            <TooltipContent>{text}</TooltipContent>
        </Tooltip>
    );
}

/**
 * Which columns the user hid or showed, as the browser remembers them for the panel's resource, over the columns that
 * start hidden. Storage may be unavailable, as in a private window, or hold anything, so only booleans of the
 * table's toggleable columns are read.
 */
function storedVisibility(key: string, columns: Column[]): ColumnVisibilityState {
    const visibility: ColumnVisibilityState = Object.fromEntries(
        columns.filter((column) => column.toggledHiddenByDefault).map((column) => [column.name, false]),
    );
    let stored: unknown;
    try {
        stored = JSON.parse(localStorage.getItem(key) ?? 'null');
    } catch {
        return visibility;
    }
    if (typeof stored !== 'object' || stored === null) return visibility;
    for (const column of columns) {
        const visible = (stored as Record<string, unknown>)[column.name];
        if (column.toggleable && typeof visible === 'boolean') visibility[column.name] = visible;
    }
    return visibility;
}

function storeVisibility(key: string, visibility: ColumnVisibilityState) {
    try {
        localStorage.setItem(key, JSON.stringify(visibility));
    } catch {
        // The choice then lasts until the page is left.
    }
}

function ariaSort(direction: false | 'asc' | 'desc') {
    if (direction === 'asc') return 'ascending';
    if (direction === 'desc') return 'descending';
    return 'none';
}

/** Whether a cell may be a link: one with its own button, such as a copyable text's, can't hold one. */
function isLinkable(column: Column) {
    return column.copyable !== true;
}

/** Where a row leads, and the cache tags of its prefetch. */
type RowTarget = { url: string; cacheTags: string[] };

type RowLinkProps = {
    target: RowTarget;
    panelPath: string;
    prefetch: true | 'click';
    focusable: boolean;
    children: ReactNode;
};

/**
 * A cell's content as a link to its row's URL, filling the cell. A URL into the panel is an Inertia link that
 * prefetches; any other is a plain link, since it may lead to a page that isn't Inertia's.
 */
function RowLink({ target, panelPath, prefetch, focusable, children }: RowLinkProps) {
    const className = '-m-2 block p-2';
    const tabIndex = focusable ? undefined : -1;
    if (!isPanelUrl(target.url, panelPath))
        return (
            <a href={target.url} className={className} tabIndex={tabIndex}>
                {children}
            </a>
        );
    return (
        <Link
            href={target.url}
            prefetch={prefetch}
            cacheTags={target.cacheTags}
            className={className}
            tabIndex={tabIndex}
        >
            {children}
        </Link>
    );
}

function SortIcon({ direction }: { direction: false | 'asc' | 'desc' }) {
    if (direction === 'asc') return <ArrowUpIcon />;
    if (direction === 'desc') return <ArrowDownIcon />;
    return <ArrowUpDownIcon className="text-muted-foreground" />;
}
