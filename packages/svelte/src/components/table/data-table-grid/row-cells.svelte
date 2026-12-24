<script lang="ts">
    import { FlexRender } from '@tanstack/svelte-table';
    import { FixedWidth } from '@/components/table/data-table-cells';
    import type { ListRow } from '@/components/table/use-rows-context';
    import { TableCell, TableHead } from '@/components/ui/table';
    import { cn } from '@/lib/cn';
    import { cellStyles, PINNED_CELL, type CellLayout } from './cell-styles';

    // `tint` is the row's, drawn over each pinned cell's own surface.
    let { row, layout, tint }: { row: ListRow; layout: CellLayout; tint: string | undefined } = $props();

    const cells = $derived.by(() => {
        const { cellStyle, pinnedProps, pinnedClassName, cellClassName, fixedWidth } = cellStyles(layout);
        return row.getVisibleCells().map((cell) => {
            const column = layout.schemaColumns.get(cell.column.id);
            const width = column && fixedWidth(cell.column);
            const headsRow = cell.column.id === layout.recordTitleColumn;
            return {
                cell,
                width,
                headsRow,
                props: {
                    'data-column': column && cell.column.id,
                    'data-halogen-table-cell': column ? cell.column.id : '',
                    'data-align': column?.alignment ?? undefined,
                    'data-fluid': column && width === undefined && !column.width ? '' : undefined,
                    ...(headsRow && { scope: 'row' }),
                    ...pinnedProps(cell.column),
                    class: cn(
                        'group/cell',
                        // The registry's header cell in a body cell's type and room.
                        headsRow && 'h-auto py-2 font-normal',
                        cellClassName(cell.column),
                        pinnedClassName(cell.column, 'z-2', cn(PINNED_CELL, tint)),
                    ),
                    style: cellStyle(cell.column),
                },
            };
        });
    });
</script>

{#each cells as { cell, headsRow, props, width } (cell.id)}
    {#if headsRow}
        <TableHead {...props}><FixedWidth {width}><FlexRender {cell} /></FixedWidth></TableHead>
    {:else}
        <TableCell {...props}><FixedWidth {width}><FlexRender {cell} /></FixedWidth></TableCell>
    {/if}
{/each}
