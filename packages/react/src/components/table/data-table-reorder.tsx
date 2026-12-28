import {
    afterVisits,
    keepPageOnRefusal,
    recordTitle,
    resourceCacheTag,
    withRecordOrder,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import type { RowState } from '@halogenhq/core/table';
import { router } from '@inertiajs/react';
import type { Row } from '@tanstack/react-table';
import type { ReactNode } from 'react';
import { MovesMenu, SortableMoves } from '@/components/fields/moves-menu';
import { SortableHandle, SortableItem, SortableList } from '@/components/fields/sortable';
import { RowMovesContext } from '@/components/table/data-table-cells';
import { TableBody, TableCell, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import type { ListFeatures } from '@/lib/table-features';
import { toast } from '@/lib/toast';

type Records = { data: ResourceRecord[] };

type Props = {
    resource: Resource;
    base: string;
    rows: Row<ListFeatures, ResourceRecord>[];
    cells: (row: Row<ListFeatures, ResourceRecord>) => ReactNode;
    // A record's own colour, over the opaque row that moves.
    tint: (row: Row<ListFeatures, ResourceRecord>) => string | undefined;
    instructions: string;
    className?: string;
};

export function DataTableReorder({ resource, base, rows, cells, tint, instructions, className }: Props) {
    const t = useTranslator();
    const byKey = new Map(rows.map((row) => [row.id, row]));
    const keyName = resource.recordRouteKeyName;
    // One write at a time, so two quick drops can't land out of order.
    const reorder = (keys: string[], key: string) =>
        void afterVisits().then(() =>
            router.post(
                `${base}/reorderings`,
                { keys, key },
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
        <RowMovesContext value={rowMoves}>
            <SortableList
                keys={rows.map((row) => row.id)}
                onReorder={reorder}
                render={<TableBody className={className} />}
            >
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
                                        className={cn('h-10 bg-card transition-none', tint(row))}
                                    />
                                }
                            >
                                <TableCell data-halogen-table-cell="" className="w-9 pe-0">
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
        </RowMovesContext>
    );
}

const rowMoves = (row: RowState) => (
    <MovesMenu title={row.title}>
        <SortableMoves value={row.key} />
    </MovesMenu>
);
