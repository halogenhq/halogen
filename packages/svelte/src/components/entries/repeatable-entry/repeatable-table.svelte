<script module lang="ts">
    import type { Alignment } from '@halogenhq/core';

    const ALIGNMENTS: Record<Alignment, string> = { start: 'text-start', center: 'text-center', end: 'text-end' };
</script>

<script lang="ts">
    import type { Component, EntryStates, RepeatableEntry } from '@halogenhq/core';
    import { gridColumns } from '@halogenhq/core/grid';
    import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
    import { cn } from '@/lib/cn';
    import type { EntrySchema } from './schema';

    let { component, items, schema }: { component: RepeatableEntry; items: EntryStates[]; schema: EntrySchema } =
        $props();

    type Column = NonNullable<RepeatableEntry['table']>[number];

    // The column's header names the cell, so the entry's own label is only read out, and its value lies in a flex box
    // that the column's alignment reaches through the entry's.
    const cellOf = (column: Column, index: number) => {
        const child = component.children[index];
        return {
            ...child,
            hiddenLabel: true,
            alignment: ('alignment' in child ? child.alignment : undefined) ?? column.alignment,
        } as Component;
    };
</script>

<div class={cn('min-w-0 overflow-x-auto', component.contained !== false && 'rounded-lg border')}>
    <Table>
        <TableHeader>
            <TableRow>
                {#each component.table as column, index (index)}
                    <TableHead
                        class={cn(
                            column.alignment && ALIGNMENTS[column.alignment],
                            column.wrapHeader && 'whitespace-normal',
                        )}
                        style={column.width ? `width: ${column.width}` : undefined}
                    >
                        <span class={cn(column.hiddenHeaderLabel && 'sr-only')}>{column.label}</span>
                    </TableHead>
                {/each}
            </TableRow>
        </TableHeader>
        <TableBody>
            {#each items as item, row (row)}
                <TableRow>
                    {#each component.table as column, index (index)}
                        <TableCell class={cn('whitespace-normal', column.alignment && ALIGNMENTS[column.alignment])}>
                            {#if component.children[index]}
                                {@render schema([cellOf(column, index)], gridColumns({}), item, row, true)}
                            {/if}
                        </TableCell>
                    {/each}
                </TableRow>
            {/each}
        </TableBody>
    </Table>
</div>
