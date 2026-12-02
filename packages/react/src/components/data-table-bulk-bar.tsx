import { router, usePage } from '@inertiajs/react';
import { Trash2Icon } from 'lucide-react';
import { useEffect, useState } from 'react';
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
import { isCursorPaginator } from '@/components/data-table-pagination';
import { Button } from '@/components/ui/button';
import { Checkbox } from '@/components/ui/checkbox';
import type { BulkSelection } from '@/hooks/use-bulk-selection';
import { resourceCacheTag } from '@/lib/cache-tags';
import { useTranslator } from '@/lib/i18n';
import type { Records, Resource, TableQuery } from '@/types';

/** The parts of a TanStack table and row with `rowSelectionFeature` that selection needs. */
type SelectableTable = {
    getSelectedRowIds: () => string[];
    getIsAllPageRowsSelected: () => boolean;
    getIsSomePageRowsSelected: () => boolean;
    toggleAllPageRowsSelected: (value?: boolean) => void;
};
type SelectableRow = { getIsSelected: () => boolean; toggleSelected: (value?: boolean) => void };

export function SelectPageCheckbox({ table }: { table: SelectableTable }) {
    const t = useTranslator();
    const all = table.getIsAllPageRowsSelected();
    return (
        <Checkbox
            aria-label={t('table.selection.select_page')}
            checked={all}
            indeterminate={!all && table.getIsSomePageRowsSelected()}
            onCheckedChange={(checked) => table.toggleAllPageRowsSelected(checked)}
        />
    );
}

export function SelectRowCheckbox({ row }: { row: SelectableRow }) {
    const t = useTranslator();
    return (
        <Checkbox
            aria-label={t('table.selection.select_row')}
            checked={row.getIsSelected()}
            onCheckedChange={(checked) => row.toggleSelected(checked)}
        />
    );
}

type Props = {
    table: SelectableTable;
    selection: BulkSelection;
    resource: Resource;
    records: Records;
    query: TableQuery;
    base: string;
    /** Moves the focus once the selected records are deleted, since the bar and its button are gone. */
    onDeleted: () => void;
};

/**
 * The selection's count and bulk delete, with the banner that extends a selected page to every matching record.
 * The server deletes record by record under the `delete` policy and flashes how many it deleted and skipped.
 */
export function DataTableBulkBar({ table, selection, resource, records, query, base, onDeleted }: Props) {
    const t = useTranslator();
    const plural = new Intl.PluralRules(usePage().props.panel.locale);
    const [confirming, setConfirming] = useState(false);
    const { allMatching, setAllMatching, clear } = selection;
    const selected = table.getSelectedRowIds();
    const total = isCursorPaginator(records) ? null : records.total;
    const count = allMatching && total !== null ? total : selected.length;
    // The model's labels are its singular and its plural, so a locale's other plural forms take the plural.
    const label = (count: number) =>
        t('table.records', {
            count,
            label: plural.select(count) === 'one' ? resource.modelLabel : resource.pluralModelLabel,
        });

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
            invalidateCacheTags: resourceCacheTag(resource.slug),
            onSuccess: () => {
                clear();
                onDeleted();
            },
        });
        setConfirming(false);
    };

    const pageCount = records.data.length;
    const canSelectAll = !allMatching && total !== null && total > pageCount && table.getIsAllPageRowsSelected();

    return (
        <div className="flex flex-col gap-2">
            <div className="flex flex-wrap items-center gap-2 rounded-lg border bg-muted/50 px-3 py-2 text-sm">
                <span className="font-medium">{t('table.selection.count', { count })}</span>
                <Button variant="ghost" size="sm" onClick={clear}>
                    {t('actions.clear')}
                </Button>
                <Button variant="destructive" size="sm" className="ml-auto" onClick={() => setConfirming(true)}>
                    <Trash2Icon />
                    {t('table.selection.delete')}
                </Button>
            </div>

            {(canSelectAll || allMatching) && (
                <div className="flex flex-wrap items-center justify-center gap-1 rounded-lg bg-muted px-3 py-2 text-sm">
                    {allMatching ? (
                        <>
                            <span>{t('table.selection.all_matching', { records: label(count) })}</span>
                            <Button variant="link" size="sm" onClick={clear}>
                                {t('table.selection.clear')}
                            </Button>
                        </>
                    ) : (
                        <>
                            <span>{t('table.selection.all_on_page', { records: label(pageCount) })}</span>
                            <Button variant="link" size="sm" onClick={() => setAllMatching(true)}>
                                {t('table.selection.select_all', { records: label(total ?? 0) })}
                            </Button>
                        </>
                    )}
                </div>
            )}

            <AlertDialog open={confirming} onOpenChange={setConfirming}>
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>{t('table.bulk_delete.heading', { records: label(count) })}</AlertDialogTitle>
                        <AlertDialogDescription>
                            {t('table.bulk_delete.description', { label: resource.pluralModelLabel })}
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>{t('actions.cancel')}</AlertDialogCancel>
                        <AlertDialogAction variant="destructive" onClick={destroy}>
                            {t('actions.delete')}
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </div>
    );
}
