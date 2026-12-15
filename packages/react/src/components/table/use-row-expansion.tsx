import { recordKey, recordTitle, type Resource, type ResourceRecord } from '@halogenhq/core';
import { lazy, useCallback, useId, useMemo, useState, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';

// A row's expansion, with the entries it shows, loads as it first shows.
const RowExpansion = lazy(() =>
    import('@/components/table/data-table-expansion').then((module) => ({
        default: module.RowExpansion,
    })),
);
const ExpandToggle = lazy(() =>
    import('@/components/table/data-table-expansion').then((module) => ({
        default: module.ExpandToggle,
    })),
);

type Options = {
    resource: Resource;
    base: string;
    embedded: boolean;
    // Draws a row's expansion from the row's own data, as the Activity page does, rather than the table's infolist.
    renderExpansion?: (record: ResourceRecord) => ReactNode;
};

// The rows that show their expansion, which loads as a prop of the list's page, so that an embedded table has none.
export function useRowExpansion({ resource, base, embedded, renderExpansion }: Options) {
    const tableId = useId();
    const infolist = embedded ? undefined : (resource.table.expansion ?? undefined);
    const expands = !!infolist || !!renderExpansion;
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
    return useMemo(() => {
        const expansionId = (rowKey: string) => `${tableId}-expansion-${encodeURIComponent(rowKey)}`;
        // `inline` on a card's first line, which its triggers keep to.
        const expandToggle = (record: ResourceRecord, inline?: boolean) => {
            const rowKey = recordKey(resource, record);
            return (
                <Suspense>
                    <ExpandToggle
                        expanded={!!expanded[rowKey]}
                        controls={expansionId(rowKey)}
                        title={recordTitle(resource, record)}
                        onToggle={() => toggleExpanded(rowKey)}
                        inline={inline}
                    />
                </Suspense>
            );
        };
        const expansion = (record: ResourceRecord, rowKey: string) =>
            expanded[rowKey] &&
            (renderExpansion ? (
                <div id={expansionId(rowKey)}>{renderExpansion(record)}</div>
            ) : (
                infolist && (
                    <Suspense>
                        <RowExpansion
                            id={expansionId(rowKey)}
                            infolist={infolist}
                            url={base}
                            recordKey={rowKey}
                            title={recordTitle(resource, record)}
                        />
                    </Suspense>
                )
            ));
        return { expands, expanded, toggleExpanded, expandToggle, expansion };
    }, [tableId, expands, expanded, toggleExpanded, resource, base, infolist, renderExpansion]);
}
