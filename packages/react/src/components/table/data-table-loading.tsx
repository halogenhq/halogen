import type { Resource } from '@halogenhq/core';
import { CardsLoading } from '@/components/table/list-cards';
import { SKELETON_ROWS } from '@/components/table/data-table-grid';
import { Skeleton } from '@/components/ui/skeleton';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useTranslator } from '@/lib/i18n';

export function DataTableLoading({ resource }: { resource: Resource }) {
    const t = useTranslator();
    const narrow = useIsBelow('sm');
    const label = t('table.loading', { label: resource.pluralModelLabel });
    if (showsCards(resource, narrow)) return <CardsLoading label={label} />;
    const columns = Math.min(Math.max(resource.table.columns.length, 1), 4);
    return (
        <div role="status" className="flex flex-col divide-y overflow-hidden rounded-xl border bg-card">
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

// A row of every column would scroll sideways on a phone, so there each record is a card, unless the table opts out,
// and a table with a columns layout lays its records out as cards at every width.
export function showsCards(resource: Resource, narrow: boolean) {
    return (
        (resource.table.columnsLayout ?? []).length > 0 || (narrow && resource.table.withoutStackedOnMobile !== true)
    );
}
