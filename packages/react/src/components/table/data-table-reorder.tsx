import {
    afterVisits,
    keepPageOnRefusal,
    recordTitle,
    resourceCacheTag,
    withRecordOrder,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { router } from '@inertiajs/react';
import type { Row } from '@tanstack/react-table';
import type { ReactNode } from 'react';
import { SortableHandle, SortableItem, SortableList } from '@/components/fields/sortable';
import { TableBody, TableCell, TableRow } from '@/components/ui/table';
import { useTranslator } from '@/lib/i18n';
import type { ListFeatures } from '@/lib/table-features';
import { toast } from '@/lib/toast';

type Records = { data: ResourceRecord[] };

type Props = {
    resource: Resource;
    base: string;
    rows: Row<ListFeatures, ResourceRecord>[];
    cells: (row: Row<ListFeatures, ResourceRecord>) => ReactNode;
    instructions: string;
    className?: string;
};

export function DataTableReorder({ resource, base, rows, cells, instructions, className }: Props) {
    const t = useTranslator();
    const byKey = new Map(rows.map((row) => [row.id, row]));
    const keyName = resource.recordRouteKeyName;
    // One write at a time, so two quick drops can't land out of order.
    const reorder = (keys: string[]) =>
        void afterVisits().then(() =>
            router.post(
                `${base}/reorderings`,
                { keys },
                {
                    preserveScroll: true,
                    preserveState: true,
                    invalidateCacheTags: resourceCacheTag(resource.slug),
                    optimistic: (props) =>
                        props.records
                            ? { records: withRecordOrder(props.records as Records, keyName, keys) }
                            : undefined,
                    onHttpException: keepPageOnRefusal(t, toast),
                },
            ),
        );
    return (
        <SortableList keys={rows.map((row) => row.id)} onReorder={reorder} render={<TableBody className={className} />}>
            {(order) =>
                order.map((key) => {
                    const row = byKey.get(key);
                    if (!row) return null;
                    return (
                        <SortableItem
                            key={key}
                            value={key}
                            render={
                                <TableRow
                                    data-record-row=""
                                    data-halogen-table-row=""
                                    data-halogen-state="unselected"
                                    className="h-row bg-card"
                                />
                            }
                        >
                            <TableCell data-halogen-table-cell="" className="w-10 ps-(--cell-padding) pe-0">
                                <SortableHandle
                                    value={key}
                                    label={recordTitle(resource, row.original)}
                                    instructions={instructions}
                                />
                            </TableCell>
                            {cells(row)}
                        </SortableItem>
                    );
                })
            }
        </SortableList>
    );
}
