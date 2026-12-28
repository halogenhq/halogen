<script lang="ts">
    import type { RowState } from '@halogenhq/core/table';
    import { setContext, type Snippet } from 'svelte';
    import { SortableHandle, SortableItem } from '@/components/fields/sortable';
    import { ROW } from '@/components/table/data-table-cells';
    import { TableCell, TableRow } from '@/components/ui/table';
    import { cn } from '@/lib/cn';

    let {
        state: row,
        instructions,
        tint,
        children,
    }: { state: RowState; instructions: string; tint: string | undefined; children: Snippet } = $props();
    setContext(ROW, () => row);
</script>

<SortableItem value={row.key}>
    {#snippet render({ props, state, children: cells })}
        <TableRow
            data-record-row=""
            data-halogen-table-row=""
            data-halogen-state="unselected"
            {...props}
            class={cn('h-10 bg-card transition-none', tint, props.class as string)}
        >
            {@render cells?.(state)}
        </TableRow>
    {/snippet}
    <TableCell class="w-9 pe-0" data-halogen-table-cell="">
        <SortableHandle value={row.key} label={row.title} {instructions} />
    </TableCell>
    {@render children()}
</SortableItem>
