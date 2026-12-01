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
    CheckIcon,
    Columns3Icon,
    MoreHorizontalIcon,
    PencilIcon,
    SearchIcon,
    Trash2Icon,
    XIcon,
} from 'lucide-react';
import { useEffect, useMemo, useState } from 'react';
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
import {
    DataTableBulkBar,
    SelectPageCheckbox,
    SelectRowCheckbox,
    useBulkSelection,
} from '@/components/data-table-bulk-bar';
import { Badge } from '@/components/ui/badge';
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
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import type { Column, Filter, Paginator, Resource, ResourceRecord, TableQuery } from '@/types';

const features = tableFeatures({
    rowSortingFeature,
    rowPaginationFeature,
    rowSelectionFeature,
    columnVisibilityFeature,
});
const helper = createColumnHelper<typeof features, ResourceRecord>();

type Props = { resource: Resource; records: Paginator<ResourceRecord>; query: TableQuery };
type Params = Record<string, string | number | undefined>;

export function DataTable({ resource, records, query }: Props) {
    const { panel } = usePage().props;
    const base = `${panel.path}/${resource.slug}`;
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
        router.get(base, data, { preserveState: true, preserveScroll: true, replace: true });
    };

    useEffect(() => {
        if (search === (query.search ?? '')) return;
        const timer = setTimeout(() => visit({ search, page: undefined }), 300);
        return () => clearTimeout(timer);
    }, [search]);

    const columns = useMemo(
        () =>
            helper.columns([
                helper.display({
                    id: 'select',
                    enableHiding: false,
                    header: ({ table }) => <SelectPageCheckbox table={table} />,
                    cell: ({ row }) => <SelectRowCheckbox row={row} />,
                }),
                ...resource.table.columns.map((column) =>
                    helper.accessor((row) => row[column.name], {
                        id: column.name,
                        header: column.label,
                        enableSorting: column.sortable,
                        enableHiding: column.toggleable,
                        cell: (info) => format(info.getValue(), column),
                    }),
                ),
                helper.display({
                    id: 'actions',
                    enableHiding: false,
                    cell: ({ row }) => (
                        <DropdownMenu>
                            <DropdownMenuTrigger
                                render={<Button variant="ghost" size="icon-sm" aria-label="Open actions" />}
                            >
                                <MoreHorizontalIcon />
                            </DropdownMenuTrigger>
                            <DropdownMenuContent align="end">
                                <DropdownMenuItem
                                    render={
                                        <Link
                                            href={`${base}/${String(row.original[resource.recordRouteKeyName])}/edit`}
                                        />
                                    }
                                >
                                    <PencilIcon />
                                    Edit
                                </DropdownMenuItem>
                                <DropdownMenuSeparator />
                                <DropdownMenuItem variant="destructive" onClick={() => setDeleting(row.original)}>
                                    <Trash2Icon />
                                    Delete
                                </DropdownMenuItem>
                            </DropdownMenuContent>
                        </DropdownMenu>
                    ),
                }),
            ]),
        [resource, base],
    );

    const sorting: SortingState = query.sort ? [{ id: query.sort, desc: query.descending }] : [];
    const pagination: PaginationState = { pageIndex: records.current_page - 1, pageSize: records.per_page };

    const table = useTable({
        features,
        columns,
        data: records.data,
        getRowId: (row) => String(row[resource.recordRouteKeyName]),
        manualSorting: true,
        manualPagination: true,
        enableMultiSort: false,
        rowCount: records.total,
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

    const title = (record: ResourceRecord) =>
        String(record[resource.recordTitleAttribute ?? resource.recordRouteKeyName] ?? '');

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
                {resource.table.filters.map((filter) => {
                    const items = [{ value: '', label: `${filter.label}: all` }, ...filterOptions(filter)];
                    return (
                        <Select
                            key={filter.name}
                            items={items}
                            value={query.filters[filter.name] ?? ''}
                            onValueChange={(value) =>
                                visit({ [`filter[${filter.name}]`]: (value as string) || undefined, page: undefined })
                            }
                        >
                            <SelectTrigger aria-label={filter.label} className="w-48">
                                <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                                {items.map((item) => (
                                    <SelectItem key={item.value} value={item.value}>
                                        {item.label}
                                    </SelectItem>
                                ))}
                            </SelectContent>
                        </Select>
                    );
                })}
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

            <div className="flex items-center justify-between text-sm text-muted-foreground">
                <span>
                    {records.total
                        ? `Showing ${records.from} to ${records.to} of ${records.total} results`
                        : 'No results'}
                </span>
                <div className="flex items-center gap-2">
                    <Button
                        variant="outline"
                        size="sm"
                        disabled={!table.getCanPreviousPage()}
                        onClick={() => table.previousPage()}
                    >
                        Previous
                    </Button>
                    <span>
                        Page {records.current_page} of {Math.max(records.last_page, 1)}
                    </span>
                    <Button
                        variant="outline"
                        size="sm"
                        disabled={!table.getCanNextPage()}
                        onClick={() => table.nextPage()}
                    >
                        Next
                    </Button>
                </div>
            </div>

            <AlertDialog open={deleting !== null} onOpenChange={(open) => !open && setDeleting(null)}>
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>Delete {deleting ? title(deleting) : resource.modelLabel}?</AlertDialogTitle>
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
                                    router.delete(`${base}/${String(deleting[resource.recordRouteKeyName])}`, {
                                        preserveScroll: true,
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

function format(value: unknown, column: Column) {
    if (column.component === 'BooleanColumn') {
        return value ? (
            <CheckIcon className="size-4" aria-label="Yes" />
        ) : (
            <XIcon className="size-4 text-muted-foreground" aria-label="No" />
        );
    }
    if (value === null || value === undefined || value === '') return <span className="text-muted-foreground">—</span>;
    if (column.component === 'DateColumn') return new Date(String(value)).toLocaleString();
    if (column.component === 'BadgeColumn') return <Badge variant="secondary">{String(value)}</Badge>;
    return String(value);
}

/** A `TernaryFilter` offers yes and no, and a `SelectFilter` its `options` (value to label). */
function filterOptions(filter: Filter) {
    if (filter.component === 'TernaryFilter') {
        return [
            { value: '1', label: `${filter.label}: yes` },
            { value: '0', label: `${filter.label}: no` },
        ];
    }
    const options = filter.options && typeof filter.options === 'object' ? filter.options : {};
    return Object.entries(options).map(([value, label]) => ({ value, label: `${filter.label}: ${String(label)}` }));
}
