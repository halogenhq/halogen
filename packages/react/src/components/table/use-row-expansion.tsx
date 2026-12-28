import { recordTitle, type Records, type Resource, type ResourceRecord } from '@halogenhq/core';
import { useCallback, useId, useMemo, useState, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import type { RowState } from '@/components/table/data-table-cells';
import { Skeleton } from '@/components/ui/skeleton';
import { lazyExport } from '@/lib/lazy';

// A row's expansion, with the entries it shows, loads as it first shows.
const RowExpansion = lazyExport(() => import('@/components/table/data-table-expansion'), 'RowExpansion');
const ExpandToggle = lazyExport(() => import('@/components/table/data-table-expansion'), 'ExpandToggle');

type Options = {
    resource: Resource;
    records: Records;
    base: string;
    embedded: boolean;
    // Draws a row's expansion from the row's own data, as the Activity page does, rather than the table's infolist.
    renderExpansion?: (record: ResourceRecord) => ReactNode;
    canExpand?: (record: ResourceRecord) => boolean;
};

// The rows that show their expansion, which loads as a prop of the list's page, so that an embedded table has none.
export function useRowExpansion({ resource, records, base, embedded, renderExpansion, canExpand }: Options) {
    const tableId = useId();
    const infolist = embedded ? undefined : (resource.table.expansion ?? undefined);
    const rowExpands = (record: ResourceRecord) => !!infolist || (!!renderExpansion && canExpand?.(record) !== false);
    // The arrows' column stays out while no row of the page has one.
    const expands = !!infolist || records.data.some(rowExpands);
    const single = !!resource.table.expandSingle;
    const [expanded, setExpanded] = useState<Record<string, boolean>>({});
    const toggleExpanded = useCallback(
        (rowKey: string) =>
            setExpanded((current) =>
                current[rowKey]
                    ? Object.fromEntries(Object.entries(current).filter(([shown]) => shown !== rowKey))
                    : single
                      ? { [rowKey]: true }
                      : { ...current, [rowKey]: true },
            ),
        [single],
    );
    // What draws a row's expansion keeps its identity as the user opens another's.
    const drawn = useMemo(() => {
        const expansionId = (rowKey: string) => `${tableId}-expansion-${encodeURIComponent(rowKey)}`;
        return {
            // `inline` on a card's first line, which its triggers keep to.
            expandToggle: ({ key, record, expands, expanded }: RowState, inline?: boolean) =>
                expands && (
                    <Suspense fallback={<Skeleton className={inline ? 'size-6' : 'size-7'} />}>
                        <ExpandToggle
                            expanded={expanded}
                            controls={expansionId(key)}
                            title={recordTitle(resource, record)}
                            onToggle={() => toggleExpanded(key)}
                            inline={inline}
                        />
                    </Suspense>
                ),
            expansion: ({ key, record, expanded }: RowState) =>
                expanded &&
                (renderExpansion ? (
                    <div id={expansionId(key)} data-without-click="">
                        {renderExpansion(record)}
                    </div>
                ) : (
                    infolist && (
                        <Suspense>
                            <RowExpansion
                                id={expansionId(key)}
                                infolist={infolist}
                                url={base}
                                recordKey={key}
                                title={recordTitle(resource, record)}
                            />
                        </Suspense>
                    )
                )),
        };
    }, [tableId, toggleExpanded, resource, base, infolist, renderExpansion]);
    return { expands, rowExpands, expanded, toggleExpanded, ...drawn };
}
