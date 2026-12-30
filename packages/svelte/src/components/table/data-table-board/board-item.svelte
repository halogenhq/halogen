<script lang="ts">
    import type { Column } from '@halogenhq/core';
    import type { RowState } from '@halogenhq/core/table';
    import { Part } from '@ui-sdk/svelte/primitive';
    import BoardCard from '@/components/table/data-table-board-card/board-card.svelte';
    import type { CardMenuController } from '@/components/table/data-table-board-menu/controller';
    import { useRows } from '@/components/table/data-table-cells';
    import { cn } from '@/lib/cn';
    import { useBoardPart } from './parts';

    let {
        state: row,
        isFixed,
        ordered,
        column,
        index,
        label,
        factsId,
        instructions,
        controller,
        columns,
        linkColumn,
    }: {
        state: RowState;
        // The key of the column that it stands in, and its place there.
        column: string;
        index: number;
        label: string;
        // It keeps to its column.
        isFixed: boolean;
        ordered: boolean;
        factsId: string;
        instructions: string;
        controller: CardMenuController;
        columns: Column[];
        linkColumn: string | undefined;
    } = $props();
    const rows = useRows();
    const movable = $derived(ordered || !isFixed);
    const selected = $derived(rows.selected.keys.has(row.key));
    const item = useBoardPart('item', () => ({
        value: row.key,
        column,
        index,
        label,
        disabled: !movable,
        fixed: isFixed,
    }));
</script>

<Part
    tag="div"
    part={item}
    props={{
        class: cn(
            'rounded-lg focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-ring data-dragging:opacity-40 data-drag-preview:opacity-100 data-drag-preview:shadow-lg data-moving:outline-2 data-moving:outline-offset-1 data-moving:outline-ring',
            movable && 'pointer-fine:cursor-grab pointer-fine:select-none',
        ),
        'data-record-row': row.key,
        'aria-label': label,
        'aria-describedby': factsId,
        'aria-rowindex': index + 1,
        'aria-selected': row.canSelect ? selected : undefined,
        children: card,
    }}
/>

{#snippet card()}
    <BoardCard
        state={row}
        {factsId}
        {label}
        {columns}
        {linkColumn}
        {controller}
        isMovable={movable}
        {isFixed}
        {instructions}
    />
{/snippet}
