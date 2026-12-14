import {
    afterRequests,
    colorClass,
    recordTitle,
    refusedWriteToasts,
    resourceCacheTag,
    withRecordOrder,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { router } from '@inertiajs/react';
import type { Row } from '@tanstack/react-table';
import { ArrowDownUpIcon, CheckIcon } from 'lucide-react';
import type { ReactNode } from 'react';
import { DisabledTrigger } from '@/components/actions/action-trigger';
import { controlSurface } from '@/components/fields/control-state';
import { SortableHandle, SortableItem, SortableList } from '@/components/fields/sortable';
import { Button } from '@/components/ui/button';
import { TableBody, TableCell, TableHead, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import type { ListFeatures } from '@/lib/table-features';
import { toast } from '@/lib/toast';

type Records = { data: ResourceRecord[] };

type ToggleProps = {
    reordering: boolean;
    onToggle: (reordering: boolean) => void;
    inTableOrder: boolean;
};

// The server writes every record's position, so the rows move only while the list shows them all in the table's order.
export function ReorderToggle({ reordering, onToggle, inTableOrder }: ToggleProps) {
    const t = useTranslator();
    const label = t(reordering ? 'table.reorder.disable' : 'table.reorder.enable');
    const icon = reordering ? <CheckIcon aria-hidden="true" /> : <ArrowDownUpIcon aria-hidden="true" />;
    if (!reordering && !inTableOrder) {
        return (
            <DisabledTrigger
                button={{ variant: 'outline', className: cn('h-control', controlSurface) }}
                content={
                    <>
                        {icon}
                        {label}
                    </>
                }
                reason={t('table.reorder.unavailable')}
            />
        );
    }
    return (
        <Button
            variant={reordering ? 'default' : 'outline'}
            className={cn('h-control', reordering ? colorClass('primary', 'solid') : controlSurface)}
            onClick={() => onToggle(!reordering)}
        >
            {icon}
            {label}
        </Button>
    );
}

export function ReorderHead({ rowSpan }: { rowSpan?: number }) {
    const t = useTranslator();
    return (
        <TableHead rowSpan={rowSpan} className="w-10">
            <span className="sr-only">{t('forms.fields.sortable.column')}</span>
        </TableHead>
    );
}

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
    const title = (key: string) => {
        const row = byKey.get(key);
        return row ? recordTitle(resource, row.original) : key;
    };
    // One write at a time, after the visits in flight, so two quick drops can't land out of order.
    const reorder = (keys: string[]) =>
        void afterRequests().then(() =>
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
                    onHttpException: (response) => {
                        refusedWriteToasts(response, t).forEach((notification) => void toast(notification));
                        return false;
                    },
                },
            ),
        );
    return (
        <SortableList
            keys={rows.map((row) => row.id)}
            onReorder={reorder}
            labelOf={title}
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
                                    className="h-row bg-card"
                                />
                            }
                        >
                            <TableCell data-halogen-table-cell="" className="w-10 pe-0">
                                <SortableHandle value={key} label={title(key)} instructions={instructions} />
                            </TableCell>
                            {cells(row)}
                        </SortableItem>
                    );
                })
            }
        </SortableList>
    );
}
