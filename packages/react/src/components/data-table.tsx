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
import { useEffect, useMemo, useState } from 'react';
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
import { resourceCacheTag } from '@/lib/cache-tags';
import { recordKey, recordTitle, recordUrl } from '@/lib/record';
import type { RecordAbilities, RecordAbility, Records, Resource, ResourceRecord, TableQuery } from '@/types';

const features = tableFeatures({
    rowSortingFeature,
    rowPaginationFeature,
    rowSelectionFeature,
    columnVisibilityFeature,
});
const helper = createColumnHelper<typeof features, ResourceRecord>();

type Props = { resource: Resource; records: Records; can: RecordAbilities; query: TableQuery };
type Params = Record<string, string | number | undefined>;

export function DataTable({ resource, records, can, query }: Props) {
    const { panel } = usePage().props;
    const base = `${panel.path}/${resource.slug}`;
    const key = (record: ResourceRecord) => recordKey(resource, record);
    const allows = (record: ResourceRecord, ability: RecordAbility) => can[key(record)]?.includes(ability) ?? false;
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
        // The schema and `canCreate` don't change with the query; the abilities belong to the records.
        router.get(base, data, {
            preserveState: true,
            preserveScroll: true,
            replace: true,
            only: ['records', 'can', 'query'],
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
                        cell: (info) => (
                            <ColumnCell column={column} value={info.getValue()} record={info.row.original} />
                        ),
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
        [resource, base, can, selectable],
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

function SortIcon({ direction }: { direction: false | 'asc' | 'desc' }) {
    if (direction === 'asc') return <ArrowUpIcon />;
    if (direction === 'desc') return <ArrowDownIcon />;
    return <ArrowUpDownIcon className="text-muted-foreground" />;
}
