import { isObject, type Alignment, type Component, type EntryStates, type RepeatableEntry } from '@halogenhq/core';
import { gridColumns, type PerSize } from '@halogenhq/core/grid';
import type { ReactNode } from 'react';
import { GridLayout } from '@/components/fields/grid';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { cn } from '@/lib/cn';

// `states` holds the values and URLs of the components in the item at `index`, and a grid that `fits` its content sizes a
// table's cell.
export type RenderSchema = (
    components: Component[],
    columns: PerSize<number>,
    states: EntryStates,
    index: number,
    fits?: boolean,
) => ReactNode;

const ALIGNMENTS: Record<Alignment, string> = { start: 'text-start', center: 'text-center', end: 'text-end' };

// Each item shows the entry's `children` with its values in `columns` columns: a card of its own, or inside a card
// (`nested`), a row between hairlines, since a card never holds another. The items stack, or lie in a grid of `grid`
// columns, each under a hairline inside a card, and lose their card or hairlines when `contained` is `false`. With `table`, the items are the rows of a
// table whose columns head the children, one cell each. Without an item it shows its `placeholder`.
export function RepeatableEntryContent({
    component,
    value,
    renderSchema,
    nested,
}: {
    component: RepeatableEntry;
    value: unknown;
    renderSchema: RenderSchema;
    nested?: boolean;
}) {
    const items = Array.isArray(value) ? value.filter(isEntryStates) : [];
    if (!items.length) return <p className="text-sm text-muted-foreground">{component.placeholder ?? '—'}</p>;
    const contained = component.contained !== false;
    const table = component.table ?? [];
    if (table.length) {
        return (
            <div className={cn('min-w-0 overflow-x-auto', contained && 'rounded-lg border')}>
                <Table>
                    <TableHeader>
                        <TableRow>
                            {table.map((column, index) => (
                                <TableHead
                                    key={index}
                                    className={cn(
                                        column.alignment && ALIGNMENTS[column.alignment],
                                        column.wrapHeader && 'whitespace-normal',
                                    )}
                                    style={column.width ? { width: column.width } : undefined}
                                >
                                    <span className={cn(column.hiddenHeaderLabel && 'sr-only')}>{column.label}</span>
                                </TableHead>
                            ))}
                        </TableRow>
                    </TableHeader>
                    <TableBody>
                        {items.map((item, row) => (
                            <TableRow key={row}>
                                {table.map((column, index) => {
                                    const child = component.children[index];
                                    return (
                                        <TableCell
                                            key={index}
                                            className={cn(
                                                'whitespace-normal',
                                                column.alignment && ALIGNMENTS[column.alignment],
                                            )}
                                        >
                                            {/* The column's header names the cell, so the entry's own label is only read out, and
                                                its value lies in a flex box that the column's alignment reaches through the entry's. */}
                                            {child &&
                                                renderSchema(
                                                    [
                                                        {
                                                            ...child,
                                                            hiddenLabel: true,
                                                            alignment:
                                                                ('alignment' in child ? child.alignment : undefined) ??
                                                                column.alignment,
                                                        } as Component,
                                                    ],
                                                    gridColumns({}),
                                                    item,
                                                    row,
                                                    true,
                                                )}
                                        </TableCell>
                                    );
                                })}
                            </TableRow>
                        ))}
                    </TableBody>
                </Table>
            </div>
        );
    }
    const columns = gridColumns(component.columns);
    // First and last items only mark the outside edges in a single column.
    const grid = Object.values(component.grid ?? {}).some((count) => count > 1);
    const rows = nested && contained && !grid;
    const frame = !contained
        ? undefined
        : !nested
          ? 'rounded-lg border p-4'
          : grid
            ? 'border-t pt-3'
            : 'border-b py-3 first:pt-0 last:border-b-0 last:pb-0';
    return (
        <GridLayout
            columns={gridColumns(component.grid ?? {})}
            className={rows ? 'gap-y-0' : contained ? 'gap-3' : 'gap-6'}
        >
            {items.map((item, index) => (
                <div key={index} className={cn('min-w-0', frame)}>
                    {renderSchema(component.children, columns, item, index)}
                </div>
            ))}
        </GridLayout>
    );
}

function isEntryStates(item: unknown): item is EntryStates {
    return isObject(item) && isObject(item.values);
}
