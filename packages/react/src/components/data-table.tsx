import { Link, router, usePage } from '@inertiajs/react';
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
    Columns3Icon,
    MoreHorizontalIcon,
    PencilIcon,
    SearchIcon,
    Trash2Icon,
} from 'lucide-react';
import { useEffect, useMemo, useState, type ReactNode } from 'react';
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
import { useBulkSelection } from '@/hooks/use-bulk-selection';
import { linkCacheTags, recordCacheTag, resourceCacheTag } from '@/lib/cache-tags';
import { recordKey, recordTitle, recordUrl } from '@/lib/record';
import type {
    Column,
    RecordAbilities,
    RecordAbility,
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
    query: TableQuery;
};
type Params = Record<string, string | number | undefined>;

/** Prefetching on hover costs a request per row the pointer crosses, so a long page prefetches on mousedown only. */
const HOVER_PREFETCH_MAX_ROWS = 50;

const NO_RECORD_URLS: RecordUrls = {};

export function DataTable({ resource, records, can, recordUrls = NO_RECORD_URLS, query }: Props) {
    const { panel } = usePage().props;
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
    const [deleting, setDeleting] = useState<ResourceRecord | null>(null);
    const [columnVisibility, setColumnVisibility] = useState<ColumnVisibilityState>({});
    const selection = useBulkSelection(query);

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
        // The schema and `canCreate` don't change with the query; the abilities and URLs belong to the records.
        router.get(base, data, {
            preserveState: true,
            preserveScroll: true,
            replace: true,
            only: ['records', 'can', 'recordUrls', 'query'],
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
                    enableHiding: false,
                    cell: ({ row }) => {
                        const editable = allows(row.original, 'update');
                        const deletable = allows(row.original, 'delete');
                        if (!editable && !deletable) return null;
                        return (
                            <DropdownMenu>
                                <DropdownMenuTrigger
                                    render={<Button variant="ghost" size="icon-sm" aria-label="Open actions" />}
                                >
                                    <MoreHorizontalIcon />
                                </DropdownMenuTrigger>
                                <DropdownMenuContent align="end">
                                    {editable && (
                                        <DropdownMenuItem
                                            render={<Link href={`${recordUrl(base, resource, row.original)}/edit`} />}
                                        >
                                            <PencilIcon />
                                            Edit
                                        </DropdownMenuItem>
                                    )}
                                    {editable && deletable && <DropdownMenuSeparator />}
                                    {deletable && (
                                        <DropdownMenuItem
                                            variant="destructive"
                                            onClick={() => setDeleting(row.original)}
                                        >
                                            <Trash2Icon />
                                            Delete
                                        </DropdownMenuItem>
                                    )}
                                </DropdownMenuContent>
                            </DropdownMenu>
                        );
                    },
                }),
            ]),
        [resource, base, can, recordUrls, selectable, prefetch],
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
        onColumnVisibilityChange: setColumnVisibility,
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
                        placeholder="Search"
                        aria-label="Search"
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
                        Columns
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
            />

            <div className="overflow-hidden rounded-lg border">
                <Table>
                    <TableHeader className="sticky top-0 z-10 bg-muted">
                        {table.getHeaderGroups().map((group) => (
                            <TableRow key={group.id}>
                                {group.headers.map((header) => (
                                    <TableHead key={header.id}>
                                        {header.isPlaceholder ? null : header.column.getCanSort() ? (
                                            <Button
                                                variant="ghost"
                                                size="sm"
                                                className="-ml-2"
                                                onClick={header.column.getToggleSortingHandler()}
                                            >
                                                <table.FlexRender header={header} />
                                                <SortIcon direction={header.column.getIsSorted()} />
                                            </Button>
                                        ) : (
                                            <table.FlexRender header={header} />
                                        )}
                                    </TableHead>
                                ))}
                            </TableRow>
                        ))}
                    </TableHeader>
                    <TableBody>
                        {table.getRowModel().rows.length ? (
                            table.getRowModel().rows.map((row) => (
                                <TableRow key={row.id}>
                                    {row.getVisibleCells().map((cell) => (
                                        <TableCell
                                            key={cell.id}
                                            className={
                                                cell.column.id === 'actions'
                                                    ? 'w-12 text-right'
                                                    : cell.column.id === 'select'
                                                      ? 'w-10'
                                                      : undefined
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
                                    No {resource.pluralModelLabel} found.
                                </TableCell>
                            </TableRow>
                        )}
                    </TableBody>
                </Table>
            </div>

            <DataTablePagination records={records} onChange={visit} />

            <AlertDialog open={deleting !== null} onOpenChange={(open) => !open && setDeleting(null)}>
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>
                            Delete {deleting ? recordTitle(resource, deleting) : resource.modelLabel}?
                        </AlertDialogTitle>
                        <AlertDialogDescription>
                            This {resource.modelLabel} will be permanently deleted.
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>Cancel</AlertDialogCancel>
                        <AlertDialogAction
                            variant="destructive"
                            onClick={() => {
                                if (deleting)
                                    router.delete(recordUrl(base, resource, deleting), {
                                        preserveScroll: true,
                                        invalidateCacheTags: resourceCacheTag(resource.slug),
                                    });
                                setDeleting(null);
                            }}
                        >
                            Delete
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </div>
    );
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
    const url = new URL(target.url, window.location.href);
    const inPanel =
        url.origin === window.location.origin &&
        (url.pathname === panelPath || url.pathname.startsWith(`${panelPath}/`));
    if (!inPanel)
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
