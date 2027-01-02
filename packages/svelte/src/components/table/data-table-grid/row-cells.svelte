<script lang="ts">
    import { PINNED_CELL } from '@halogenhq/core/table';
    import { FlexRender } from '@tanstack/svelte-table';
    import { untrack } from 'svelte';
    import { FixedWidth } from '@/components/table/data-table-cells';
    import type { ListRow } from '@/components/table/use-rows-context.svelte';
    import { TableCell, TableHead } from '@/components/ui/table';
    import { cn } from '@/lib/cn';
    import { cellStyles, type CellLayout } from './cell-styles';

    // `tint` is the row's, drawn over each pinned cell's own surface.
    let { row, layout, tint }: { row: ListRow; layout: CellLayout; tint: string | undefined } = $props();

    // The columns' methods read the table's options, which every sort sets anew. What the cells show of them, `layout`
    // tells by changing.
    const cells = $derived.by(() => {
        const [shown, placed, over] = [row, layout, tint];
        return untrack(() => cellsOf(shown, placed, over));
    });

    function cellsOf(row: ListRow, layout: CellLayout, tint: string | undefined) {
        const { cellStyle, pinnedProps, pinnedClass, cellClass, fixedWidth } = cellStyles(layout);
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
                    ...pinnedProps(cell.column),
                    class: cn(
                        'group/cell',
                        // The registry's header cell in a body cell's type and room.
                        headsRow && 'h-auto py-2 font-normal',
                        cellClass(cell.column),
                        pinnedClass(cell.column, 'z-2', cn(PINNED_CELL, tint)),
                    ),
                    style: cellStyle(cell.column),
                },
            };
        });
    }
</script>

{#each cells as { cell, headsRow, props, width } (cell.id)}
    {#if headsRow}
        <TableHead {...props} scope="row">
            <FixedWidth {width}><FlexRender {cell} /></FixedWidth>
        </TableHead>
    {:else}
        <TableCell {...props}>
            <FixedWidth {width}><FlexRender {cell} /></FixedWidth>
        </TableCell>
    {/if}
{/each}
