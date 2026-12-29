<script lang="ts">
    import type { RowState } from '@halogenhq/core/table';
    import { setContext } from 'svelte';
    import { ROW } from '@/components/table/data-table-cells';
    import type { CellLayout } from '@/components/table/data-table-grid/cell-styles';
    import RowCells from '@/components/table/data-table-grid/row-cells.svelte';
    import type { ListRow } from '@/components/table/use-rows-context.svelte';
    import { TableCell, TableRow } from '@/components/ui/table';
    import { cn } from '@/lib/cn';
    import { parts } from './parts';
    import TreeHandle from './tree-handle.svelte';

    let {
        row,
        state: given,
        level,
        fixed,
        layout,
        instructions,
        tint,
    }: {
        row: ListRow;
        state: RowState;
        // The row's while a move shows, counted from 1.
        level: number;
        // The list doesn't hold its parent.
        fixed: boolean;
        layout: CellLayout;
        instructions: string;
        tint: string | undefined;
    } = $props();
    const shown = $derived(given.tree ? { ...given, tree: { ...given.tree, level } } : given);
    setContext(ROW, () => shown);
</script>

<parts.Item value={given.key}>
    {#snippet render({ props, state, children })}
        <TableRow
            data-record-row=""
            data-halogen-table-row=""
            data-halogen-state="unselected"
            aria-level={level}
            {...props}
            class={cn(
                'tree-row relative h-10 transition-none bg-card hover:bg-card group-data-[halogen-density=comfortable]/table:h-12',
                tint,
            )}
        >
            {@render children?.(state)}
        </TableRow>
    {/snippet}
    <TableCell class="w-9 pe-0" data-halogen-table-cell="">
        <TreeHandle value={given.key} title={given.title} {fixed} {instructions} />
    </TableCell>
    <RowCells {row} {layout} {tint} />
</parts.Item>
