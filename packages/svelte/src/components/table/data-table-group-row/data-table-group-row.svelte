<script lang="ts">
    import type { Snippet } from 'svelte';
    import { CELL } from '@/components/table/data-table-cells';
    import { TableCell, TableRow } from '@/components/ui/table';
    import { cn } from '@/lib/cn';
    import GroupTitle from './group-title.svelte';

    let {
        columns,
        title,
        collapsible,
        collapsed,
        onToggle,
        summary,
    }: {
        columns: number;
        title: string;
        collapsible: boolean;
        collapsed: boolean;
        onToggle: () => void;
        // At the heading's end, for a group that is collapsed or sums up a single column.
        summary?: Snippet;
    } = $props();
</script>

<TableRow class="bg-muted hover:bg-muted" data-group-row="">
    <TableCell class={cn(CELL, 'py-1')} colspan={columns}>
        <!-- As wide as the table's box at most, where a table that scrolls is wider. -->
        <div
            class="sticky start-(--select-padding,var(--cell-padding)) flex w-fit max-w-[calc(100cqw-(--spacing(8)))] flex-wrap items-center gap-x-3 gap-y-0.5 whitespace-normal"
        >
            <GroupTitle {title} {collapsible} {collapsed} onToggle={() => onToggle()} />
            {@render summary?.()}
        </div>
    </TableCell>
</TableRow>
