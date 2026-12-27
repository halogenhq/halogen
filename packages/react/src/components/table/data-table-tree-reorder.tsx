import {
    recordTitle,
    type RecordParents,
    type Records,
    type RecordVersions,
    type Resource,
    type ResourceRecord,
} from '@halogenhq/core';
import { recordMove, withRecordMove, type RowRules } from '@halogenhq/core/table';
import {
    drawnRows,
    treeRowsOf,
    treeSortable,
    treeSortableMessage,
    type TreeMoveDetails,
    type TreeReorderRow,
} from '@halogenhq/core/tree-sortable';
import type { Row } from '@tanstack/react-table';
import { createParts } from '@ui-sdk/react/primitive';
import { GripVerticalIcon } from 'lucide-react';
import { memo, useMemo, type ReactNode } from 'react';
import { Button } from '@/components/patterns/button';
import { NameTip, Reason } from '@/components/patterns/tip';
import type { RecordNesting } from '@/components/table/use-record-tree';
import { TableBody, TableCell, TableRow } from '@/components/ui/table';
import { useIsBelow } from '@/hooks/use-breakpoint';
import { useRecordWrite } from '@/hooks/use-record-write';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import type { ListFeatures } from '@/lib/table-features';
import { toast } from '@/lib/toast';

const parts = createParts(treeSortable, { root: 'tbody', item: 'tr', handle: 'button' });

type ListRow = Row<ListFeatures, ResourceRecord>;

type Props = {
    resource: Resource;
    base: string;
    rules: RowRules;
    versions: RecordVersions;
    // Those of the closed branches too, which move with their own.
    rows: ListRow[];
    nesting: RecordNesting;
    // `level` is the row's while a move shows, counted from 1.
    cells: (row: ListRow, level: number) => ReactNode;
    tint: (row: ListRow) => string | undefined;
    instructions: string;
    className?: string;
};

export function DataTableTreeReorder({
    resource,
    base,
    rules,
    versions,
    rows,
    nesting,
    cells,
    tint,
    instructions,
    className,
}: Props) {
    const t = useTranslator();
    const write = useRecordWrite(resource);
    const phone = useIsBelow('sm');
    const { tree, closed, toggle } = nesting;
    const byKey = useMemo(() => new Map(rows.map((row) => [row.id, row])), [rows]);
    const value = useMemo(() => treeRowsOf(tree), [tree]);
    const titleOf = (key: string) => recordTitle(resource, byKey.get(key)!.original);

    const move = (_: TreeReorderRow[], details: TreeMoveDetails) => {
        const { key, parent } = details;
        const record = byKey.get(key)!.original;
        if (parent !== (nesting.parents[key] ?? null) && !rules.allows(record, 'update')) {
            details.cancel();
            toast({ status: 'danger', title: t('table.tree.refused', { title: titleOf(key) }) });
            return;
        }
        const place = recordMove(tree, details);
        // The row would go out of sight under a closed one.
        if (parent !== null) toggle(parent, true);
        write({
            method: 'post',
            url: `${base}/reorderings`,
            data: () => ({ ...place, ...(versions[key] !== undefined && { version: versions[key] }) }),
            optimistic: ({ records, recordParents }) =>
                records && recordParents
                    ? withRecordMove(
                          records as Records,
                          recordParents as RecordParents,
                          resource.recordRouteKeyName,
                          place,
                      )
                    : {},
        });
    };

    return (
        <parts.Root
            render={<TableBody className={className} />}
            value={value}
            onValueChange={move}
            maxDepth={resource.table.tree?.maxDepth}
            indent={phone ? 16 : 24}
            message={treeSortableMessage(t)}
        >
            {(state: { rows: TreeReorderRow[]; moving: string[] }) =>
                drawnRows(state.rows, closed, state.moving).map(({ key, depth }) => {
                    const row = byKey.get(key);
                    if (!row) return null;
                    return (
                        <TreeRow
                            key={key}
                            row={row}
                            title={titleOf(key)}
                            level={depth + 1}
                            fixed={tree.hidden.has(key)}
                            instructions={instructions}
                            tint={tint(row)}
                            cells={cells}
                        />
                    );
                })
            }
        </parts.Root>
    );
}

type TreeRowProps = {
    row: ListRow;
    title: string;
    level: number;
    fixed: boolean;
    instructions: string;
    tint: string | undefined;
    cells: Props['cells'];
};

// A move draws the rows whose level it changes, and leaves the others.
const TreeRow = memo(function TreeRow({ row, title, level, fixed, instructions, tint, cells }: TreeRowProps) {
    return (
        <parts.Item
            value={row.id}
            render={
                <TableRow
                    data-record-row=""
                    data-halogen-table-row=""
                    data-halogen-state="unselected"
                    className={cn(
                        'tree-row relative h-10 bg-card group-data-[halogen-density=comfortable]/table:h-12 data-moving:z-1 data-moving:outline-2 data-moving:-outline-offset-2 data-moving:outline-ring data-dragging:outline-0',
                        tint,
                    )}
                />
            }
        >
            <TableCell data-halogen-table-cell="" className="w-9 pe-0">
                <Handle value={row.id} title={title} fixed={fixed} instructions={instructions} />
            </TableCell>
            {cells(row, level)}
        </parts.Item>
    );
});

function Handle({
    value,
    title,
    fixed,
    instructions,
}: Pick<TreeRowProps, 'title' | 'fixed' | 'instructions'> & { value: string }) {
    const t = useTranslator();
    const name = t('forms.fields.sortable.handle', { label: title });
    const icon = <GripVerticalIcon aria-hidden="true" />;
    if (fixed)
        return (
            <Reason
                text={t('table.tree.fixed', { title })}
                render={
                    <Button variant="ghost" size="icon-sm" aria-label={name} aria-disabled className="opacity-50" />
                }
            >
                {icon}
            </Reason>
        );
    return (
        <NameTip
            name={name}
            render={
                <parts.Handle
                    value={value}
                    label={title}
                    aria-describedby={instructions}
                    className="cursor-grab touch-none active:cursor-grabbing"
                    render={<Button variant="ghost" size="icon-sm" />}
                />
            }
        >
            {icon}
        </NameTip>
    );
}
