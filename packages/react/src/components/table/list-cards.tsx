import type { Column, RecordGroup, Resource, ResourceRecord } from '@halogenhq/core';
import { groupId, type GroupedRows } from '@halogenhq/core/table';
import type { Row } from '@tanstack/react-table';
import { Fragment, lazy, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { RowsContext, type RowsContextValue, type SelectableTable } from '@/components/table/data-table-cells';
import { SKELETON_ROWS } from '@/components/table/data-table-grid';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';
import type { ListFeatures } from '@/lib/table-features';

// A list's cards, on a phone or for a columns layout, load as they first show.
const DataTableCards = lazy(() =>
    import('@/components/table/data-table-cards').then((module) => ({
        default: module.DataTableCards,
    })),
);
const SelectCardsPage = lazy(() =>
    import('@/components/table/data-table-cards').then((module) => ({
        default: module.SelectCardsPage,
    })),
);
const DataTableGroupHeading = lazy(() =>
    import('@/components/table/data-table-group-row').then((module) => ({
        default: module.DataTableGroupHeading,
    })),
);

type Props = {
    resource: Resource;
    table: SelectableTable;
    rowsContext: RowsContextValue;
    runs: GroupedRows<Row<ListFeatures, ResourceRecord>>[];
    rows: number;
    selectable: boolean;
    loading: boolean;
    columns: Column[];
    linkColumn: string | undefined;
    recordKey: (record: ResourceRecord) => string;
    isCollapsed: (group: RecordGroup | null) => boolean;
    groupProps: (group: RecordGroup) => {
        title: string;
        collapsible: boolean;
        collapsed: boolean;
        onToggle: () => void;
    };
    empty: ReactNode;
};

// A list's records as cards, which share the rows' context with the table's rows.
export function ListCards({
    resource,
    table,
    rowsContext,
    runs,
    rows,
    selectable,
    loading,
    columns,
    linkColumn,
    recordKey,
    isCollapsed,
    groupProps,
    empty,
}: Props) {
    const t = useTranslator();
    const placeholder = <CardsLoading label={t('table.loading', { label: resource.pluralModelLabel })} />;
    return (
        <RowsContext value={rowsContext}>
            {rows ? (
                <Suspense fallback={placeholder}>
                    {selectable && <SelectCardsPage table={table} />}
                    {runs.map((run, index) => (
                        <Fragment key={run.group ? groupId(run.group) : `rows-${index}`}>
                            {run.group && <DataTableGroupHeading {...groupProps(run.group)} />}
                            {!isCollapsed(run.group) && (
                                <DataTableCards
                                    label={
                                        run.group
                                            ? groupProps(run.group).title
                                            : (resource.table.heading ?? resource.navigationLabel)
                                    }
                                    records={run.rows.map((row) => row.original)}
                                    recordKey={recordKey}
                                    columns={columns}
                                    layout={resource.table.columnsLayout ?? []}
                                    grid={resource.table.contentGrid}
                                    linkColumn={linkColumn}
                                    loading={loading}
                                />
                            )}
                        </Fragment>
                    ))}
                </Suspense>
            ) : loading ? (
                placeholder
            ) : (
                <div className="rounded-xl border bg-card">{empty}</div>
            )}
        </RowsContext>
    );
}

export function CardsLoading({ label }: { label: string }) {
    return (
        <div role="status" className="flex flex-col gap-3">
            <span className="sr-only">{label}</span>
            {Array.from({ length: SKELETON_ROWS }, (_, index) => (
                <Skeleton key={index} className="h-24 rounded-lg motion-reduce:animate-none" />
            ))}
        </div>
    );
}
