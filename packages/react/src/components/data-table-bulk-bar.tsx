import { router } from '@inertiajs/react';
import { functionalUpdate, type RowSelectionState, type Updater } from '@tanstack/react-table';
import { Trash2Icon } from 'lucide-react';
import { useEffect, useState } from 'react';
import type { CursorPaginator } from '@/components/data-table-pagination';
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
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import type { Paginator, Resource, ResourceRecord, TableQuery } from '@/types';

/** The parts of a TanStack table and row with `rowSelectionFeature` that selection needs. */
type SelectableTable = {
    getSelectedRowIds: () => string[];
    getIsAllPageRowsSelected: () => boolean;
    getIsSomePageRowsSelected: () => boolean;
    toggleAllPageRowsSelected: (value?: boolean) => void;
};
type SelectableRow = { getIsSelected: () => boolean; toggleSelected: (value?: boolean) => void };

export type BulkSelection = ReturnType<typeof useBulkSelection>;

/**
 * The selected rows, kept across pages, and whether every record the search and filters match is selected.
 * A new search or filter clears both, and deselecting any row leaves "all matching".
 */
export function useBulkSelection(query: TableQuery) {
    const [rowSelection, setRowSelection] = useState<RowSelectionState>({});
    const [allMatching, setAllMatching] = useState(false);
    const scope = JSON.stringify([query.search, query.filters]);

    const clear = () => {
        setRowSelection({});
        setAllMatching(false);
    };

    useEffect(clear, [scope]);

    const onRowSelectionChange = (updater: Updater<RowSelectionState>) => {
        const next = functionalUpdate(updater, rowSelection);
        if (Object.keys(rowSelection).some((id) => !next[id])) setAllMatching(false);
        setRowSelection(next);
    };

    return { rowSelection, onRowSelectionChange, allMatching, setAllMatching, clear };
}

export function SelectPageCheckbox({ table }: { table: SelectableTable }) {
    const all = table.getIsAllPageRowsSelected();
    return (
        <Checkbox
            aria-label="Select page"
            checked={all}
            indeterminate={!all && table.getIsSomePageRowsSelected()}
            onCheckedChange={(checked) => table.toggleAllPageRowsSelected(checked)}
        />
    );
}

export function SelectRowCheckbox({ row }: { row: SelectableRow }) {
    return (
        <Checkbox
            aria-label="Select row"
            checked={row.getIsSelected()}
            onCheckedChange={(checked) => row.toggleSelected(checked)}
        />
    );
}

type Props = {
    table: SelectableTable;
    selection: BulkSelection;
    resource: Resource;
    records: Paginator<ResourceRecord> | CursorPaginator<ResourceRecord>;
    query: TableQuery;
    base: string;
};

/**
 * The selection's count and bulk delete, with the banner that extends a selected page to every matching record.
 * The server deletes record by record under the `delete` policy and flashes how many it deleted and skipped.
 */
export function DataTableBulkBar({ table, selection, resource, records, query, base }: Props) {
    const [confirming, setConfirming] = useState(false);
    const { allMatching, setAllMatching, clear } = selection;
    const selected = table.getSelectedRowIds();
    const total = 'total' in records && typeof records.total === 'number' ? records.total : null;
    const count = allMatching && total !== null ? total : selected.length;
    const label = (n: number) => `${n} ${n === 1 ? resource.modelLabel : resource.pluralModelLabel}`;

    useEffect(() => {
        if (allMatching && !table.getIsAllPageRowsSelected()) table.toggleAllPageRowsSelected(true);
    }, [allMatching, records.data]);

    if (count === 0) return null;

    const destroy = () => {
        const params = new URLSearchParams();
        if (query.search) params.set('search', query.search);
        for (const [name, value] of Object.entries(query.filters)) params.set(`filter[${name}]`, value);
        const url = allMatching && params.size ? `${base}/bulk-deletions?${params}` : `${base}/bulk-deletions`;
        router.post(url, allMatching ? { all: true } : { keys: selected }, {
            preserveScroll: true,
            onSuccess: clear,
        });
        setConfirming(false);
    };

    const pageCount = records.data.length;
    const canSelectAll = !allMatching && total !== null && total > pageCount && table.getIsAllPageRowsSelected();

    return (
        <div className="flex flex-col gap-2">
            <div className="flex flex-wrap items-center gap-2 rounded-lg border bg-muted/50 px-3 py-2 text-sm">
                <span className="font-medium">{count} selected</span>
                <Button variant="ghost" size="sm" onClick={clear}>
                    Clear
                </Button>
                <Button variant="destructive" size="sm" className="ml-auto" onClick={() => setConfirming(true)}>
                    <Trash2Icon />
                    Delete selected
                </Button>
            </div>

            {(canSelectAll || allMatching) && (
                <div className="flex flex-wrap items-center justify-center gap-1 rounded-lg bg-muted px-3 py-2 text-sm">
                    {allMatching ? (
                        <>
                            <span>All {label(count)} matching are selected.</span>
                            <Button variant="link" size="sm" onClick={clear}>
                                Clear selection
                            </Button>
                        </>
                    ) : (
                        <>
                            <span>All {label(pageCount)} on this page are selected.</span>
                            <Button variant="link" size="sm" onClick={() => setAllMatching(true)}>
                                Select all {label(total ?? 0)} matching
                            </Button>
                        </>
                    )}
                </div>
            )}

            <AlertDialog open={confirming} onOpenChange={setConfirming}>
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>Delete {label(count)}?</AlertDialogTitle>
                        <AlertDialogDescription>
                            The selected {resource.pluralModelLabel} will be permanently deleted. Any you aren't allowed
                            to delete are skipped.
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>Cancel</AlertDialogCancel>
                        <AlertDialogAction variant="destructive" onClick={destroy}>
                            Delete
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </div>
    );
}
