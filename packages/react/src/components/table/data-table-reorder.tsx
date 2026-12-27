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
import { SortableHandle, SortableItem, SortableList, SortableMove } from '@/components/fields/sortable';
import { RowMovesContext, type RowState } from '@/components/table/data-table-cells';
import { RowMovesMenu } from '@/components/table/row-moves-menu';
import { DropdownMenuItem } from '@/components/ui/dropdown-menu';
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

const rowMoves = (row: RowState) => <RowMoves row={row} />;

function RowMoves({ row }: { row: RowState }) {
    const t = useTranslator();
    const move = (by: number, label: string) => (
        <SortableMove
            value={row.key}
            by={by}
            render={(props, { disabled }) => (
                <DropdownMenuItem {...props} disabled={disabled}>
                    {label}
                </DropdownMenuItem>
            )}
        />
    );
    return (
        <RowMovesMenu title={row.title}>
            {move(-1, t('table.reorder.move_up'))}
            {move(1, t('table.reorder.move_down'))}
        </RowMovesMenu>
    );
}
