import { Link, router, usePage } from '@inertiajs/react';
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
    PencilIcon,
    SearchIcon,
    Trash2Icon,
} from 'lucide-react';
import { useEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { useActionRunner } from '@/components/actions/action-runner';
import { RecordActions } from '@/components/actions/record-actions';
import { isPanelUrl } from '@/components/actions/action-trigger';
import { DataTablePagination, isCursorPaginator } from '@/components/data-table-pagination';
import { TableFilters } from '@/components/filters/table-filters';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { ColumnCell } from '@/components/columns/column-cell';
import { DataTableBulkBar, SelectPageCheckbox, SelectRowCheckbox } from '@/components/data-table-bulk-bar';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuCheckboxItem,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Input } from '@/components/ui/input';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useBulkSelection } from '@/hooks/use-bulk-selection';
import { linkCacheTags, recordCacheTag, resourceCacheTag } from '@/lib/cache-tags';
import { useTranslator } from '@/lib/i18n';
import { recordKey, recordTitle, recordUrl } from '@/lib/record';
import type {
    Alignment,
    Breakpoint,
    Column,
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

type Props = {
    resource: Resource;
    records: Records;
    can: RecordAbilities;
    recordUrls?: RecordUrls;
    recordActions?: RecordActionStates;
    query: TableQuery;
};
type Params = Record<string, string | number | undefined>;

/** Prefetching on hover costs a request per row the pointer crosses, so a long page prefetches on mousedown only. */
const HOVER_PREFETCH_MAX_ROWS = 50;

const NO_RECORD_URLS: RecordUrls = {};
const NO_RECORD_ACTIONS: RecordActionStates = {};
const NO_STATES: RecordActionStates[string] = {};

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
    query,
}: Props) {
    const {
        props: { panel },
        url,
    } = usePage();
    const t = useTranslator();
    const base = `${panel.path}/${resource.slug}`;
    const key = (record: ResourceRecord) => recordKey(resource, record);
    const allows = (record: ResourceRecord, ability: RecordAbility) => can[key(record)]?.includes(ability) ?? false;
    // A row leads where the table's `record_url` says, or else to the record's edit page, or its View page when
    // the user may only view it.
    const rowTarget = (record: ResourceRecord): RowTarget | null => {
        const rowKey = key(record);
        if (Object.hasOwn(recordUrls, rowKey)) {
            const url = recordUrls[rowKey];
            return url === null ? null : { url, cacheTags: linkCacheTags(panel.path, url) };
        }
        const cacheTags = [resourceCacheTag(resource.slug), recordCacheTag(resource.slug, rowKey)];
        if (allows(record, 'update')) return { url: `${recordUrl(base, resource, record)}/edit`, cacheTags };
        if (allows(record, 'view')) return { url: recordUrl(base, resource, record), cacheTags };
        return null;
    };
    const linkedColumns = resource.table.columns.filter(isLinkable).map((column) => column.name);
    const prefetch = records.per_page > HOVER_PREFETCH_MAX_ROWS ? 'click' : true;
    const selectable = records.data.some((record) => allows(record, 'delete'));
    const [search, setSearch] = useState(query.search ?? '');
    const [deleting, setDeleting] = useState<{ record: ResourceRecord; index: number } | null>(null);
    const visibilityKey = `halogen:columns:${panel.path}/${resource.slug}`;
    const [columnVisibility, setColumnVisibility] = useState(() =>
        storedVisibility(visibilityKey, resource.table.columns),
    );
    const schemaColumns = new Map(resource.table.columns.map((column) => [column.name, column]));
    const selection = useBulkSelection(query);
    const tableElement = useRef<HTMLTableElement>(null);
    // The trigger of the menu that opened the delete dialog, where the focus returns when the dialog closes. The
    // menu item that opened it is gone by then.
    const deleteTrigger = useRef<HTMLElement | null>(null);
    const runner = useActionRunner(resource.slug, base);

    const visit = (changes: Params) => {
        const params: Params = {
            search: query.search ?? undefined,
            sort: query.sort ? `${query.descending ? '-' : ''}${query.sort}` : undefined,
            page: query.page ?? undefined,
            per_page: query.perPage ?? undefined,
            ...Object.fromEntries(Object.entries(query.filters).map(([name, value]) => [`filter[${name}]`, value])),
            ...changes,
        };
        const data = Object.fromEntries(
            Object.entries(params).filter(([, value]) => value !== undefined && value !== ''),
        );
        // The schema and `canCreate` don't change with the query; the abilities, URLs and actions belong to the records.
        router.get(base, data, {
            preserveState: true,
            preserveScroll: true,
            replace: true,
            only: ['records', 'can', 'recordUrls', 'recordActions', 'query'],
        });
    };

    useEffect(() => {
        if (search === (query.search ?? '')) return;
        const timer = setTimeout(() => visit({ search, page: undefined }), 300);
        return () => clearTimeout(timer);
    }, [search]);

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
                    cell: ({ row }) => {
                        const url = recordUrl(base, resource, row.original);
                        const editable = allows(row.original, 'update');
                        const deletable = allows(row.original, 'delete');
                        return (
                            <RecordActions
                                items={resource.table.recordActions}
                                states={recordActions[key(row.original)] ?? NO_STATES}
                                recordUrl={url}
                                runner={runner}
                                view="link"
                                menuItems={
                                    editable || deletable
                                        ? (trigger) => (
                                              <BuiltinItems
                                                  editUrl={editable ? `${url}/edit` : null}
                                                  onDelete={
                                                      deletable
                                                          ? () => {
                                                                deleteTrigger.current = trigger();
                                                                setDeleting({ record: row.original, index: row.index });
                                                            }
                                                          : null
                                                  }
                                              />
                                          )
                                        : undefined
                                }
                            />
                        );
                    },
                }),
            ]),
        [resource, base, can, recordUrls, recordActions, runner.running, selectable, prefetch, t],
    );

    const sorting: SortingState = query.sort ? [{ id: query.sort, desc: query.descending }] : [];
    const cursored = isCursorPaginator(records);
    const pagination: PaginationState = {
        pageIndex: cursored ? 0 : records.current_page - 1,
        pageSize: records.per_page,
    };

    const table = useTable({
        features,
        columns,
        data: records.data,
        getRowId: key,
        enableRowSelection: (row) => allows(row.original, 'delete'),
        manualSorting: true,
        manualPagination: true,
        enableMultiSort: false,
        // With a default sort, a list the user stops sorting is sorted by default again, so the toggle only
        // flips the direction.
        enableSortingRemoval: !resource.table.defaultSort,
        rowCount: cursored ? undefined : records.total,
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

    return (
        <div className="flex flex-col gap-4">
            <div className="flex flex-wrap items-center gap-2">
                <div className="relative w-full max-w-sm">
                    <SearchIcon className="absolute top-1/2 left-2.5 size-4 -translate-y-1/2 text-muted-foreground" />
                    <Input
                        value={search}
                        onChange={(e) => setSearch(e.target.value)}
                        placeholder={t('table.search')}
                        aria-label={t('table.search')}
                        className="pl-8"
                    />
                </div>
                <TableFilters
                    filters={resource.table.filters}
                    values={query.filters}
                    onChange={(name, value) => visit({ [`filter[${name}]`]: value, page: undefined })}
                />
                <DropdownMenu>
                    <DropdownMenuTrigger render={<Button variant="outline" className="ml-auto" />}>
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

            {/* Rendered on every page, since a selection made on another page outlives this one's rows. */}
            <DataTableBulkBar
                table={table}
                selection={selection}
                resource={resource}
                records={records}
                query={query}
                base={base}
                onDeleted={() => tableElement.current?.caption?.focus()}
            />

            <div className="overflow-hidden rounded-lg border">
                <Table ref={tableElement}>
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
                        {table.getRowModel().rows.length ? (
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
                            <TableRow>
                                <TableCell
                                    colSpan={table.getVisibleLeafColumns().length}
                                    className="h-24 text-center text-muted-foreground"
                                >
                                    {t('table.empty', { label: resource.pluralModelLabel })}
                                </TableCell>
                            </TableRow>
                        )}
                    </TableBody>
                </Table>
            </div>

            <DataTablePagination records={records} onChange={visit} />

            {runner.modal}

            <AlertDialog open={deleting !== null} onOpenChange={(open) => !open && setDeleting(null)}>
                <AlertDialogContent
                    // A deleted row's trigger is gone, and the focus moves to the row that takes its place instead.
                    finalFocus={() => (deleteTrigger.current?.isConnected ? deleteTrigger.current : false)}
                >
                    <AlertDialogHeader>
                        <AlertDialogTitle>
                            {t('table.delete.heading', {
                                title: deleting ? recordTitle(resource, deleting.record) : resource.modelLabel,
                            })}
                        </AlertDialogTitle>
                        <AlertDialogDescription>
                            {t('table.delete.description', { label: resource.modelLabel })}
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>{t('actions.cancel')}</AlertDialogCancel>
                        <AlertDialogAction
                            variant="destructive"
                            onClick={() => {
                                if (deleting)
                                    router.delete(recordUrl(base, resource, deleting.record), {
                                        preserveScroll: true,
                                        invalidateCacheTags: resourceCacheTag(resource.slug),
                                        // On another URL, such as the list without its search, the focus is
                                        // the visit's, on the page's heading.
                                        onSuccess: (next) => {
                                            if (next.url === url) focusRow(tableElement.current, deleting.index);
                                        },
                                    });
                                setDeleting(null);
                            }}
                        >
                            {t('actions.delete')}
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </div>
    );
}

type BuiltinItemsProps = {
    /** The record's edit page, when the user may update it. */
    editUrl: string | null;
    /** Opens the delete dialog, when the user may delete the record. */
    onDelete: (() => void) | null;
};

/** The row menu's Edit and Delete, which follow the record's actions there. */
function BuiltinItems({ editUrl, onDelete }: BuiltinItemsProps) {
    const t = useTranslator();
    return (
        <>
            {editUrl && (
                <DropdownMenuItem render={<Link href={editUrl} />}>
                    <PencilIcon />
                    {t('actions.edit')}
                </DropdownMenuItem>
            )}
            {editUrl && onDelete && <DropdownMenuSeparator />}
            {onDelete && (
                <DropdownMenuItem variant="destructive" onClick={onDelete}>
                    <Trash2Icon />
                    {t('actions.delete')}
                </DropdownMenuItem>
            )}
        </>
    );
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
                className="ml-1 inline-flex align-middle text-muted-foreground hover:text-foreground focus-visible:text-foreground focus-visible:outline-none"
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

/**
 * Focuses the row now at `index` after a delete, which is the one that followed the deleted row, or else the last
 * row, or else the table's caption. In the row, the focus goes to the link that leads to the record, or else to its
 * first control.
 */
function focusRow(table: HTMLTableElement | null, index: number) {
    if (!table) return;
    const rows = table.querySelectorAll<HTMLElement>('tr[data-record-row]');
    const row = rows[Math.min(index, rows.length - 1)];
    const target =
        row?.querySelector<HTMLElement>('a[href]:not([tabindex="-1"])') ??
        row?.querySelector<HTMLElement>('button, [tabindex="0"]') ??
        table.caption;
    target?.focus();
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
