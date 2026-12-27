<script lang="ts">
    import type { Alignment, Column } from '@halogenhq/core';
    import { leadsToRecord } from '@halogenhq/core/table';
    import { cn } from '@/lib/cn';
    import { useRow, useRows } from './context';
    import ValueCell from './value-cell.svelte';

    const TITLE_ALIGNMENTS: Record<Alignment, string> = {
        start: '-mx-1',
        center: 'mx-auto',
        end: 'ms-auto -me-1',
    };

    // A `card` gives its title its own room, which a table's cell takes from its column.
    let {
        column,
        value,
        truncate,
        card,
        withoutDescription,
    }: {
        column: Column;
        value: unknown;
        truncate?: boolean;
        card?: boolean;
        withoutDescription?: boolean;
    } = $props();
    const rows = useRows();
    const row = useRow();
    const isTitle = $derived(!card && column.name === rows.title);
    const isRelated = $derived(!card && !isTitle && leadsToRecord(row().record, column, rows.panelPath));
    const cell = $derived({
        column,
        value,
        truncate: truncate || isTitle || isRelated,
        withoutDescription,
    });
</script>

<!-- It repeats from row to row, so it leaves the room to the record's own columns. The padding holds its focus ring. -->
{#if isRelated}
    <div class="-m-1 p-1 group-data-fluid/cell:max-w-46"><ValueCell {...cell} /></div>
{:else if isTitle}
    <!-- The title's width keeps to the side of the cell that the column aligns its content to, as its header does, and
         its text cuts itself with an ellipsis, which a box around its lines can't draw. The padding holds the outline of a
         link in it. Its measure is what it asks of the table, and it fills the share that the table then gives its
         column: a percentage's minimum counts for nothing as a table sizes its columns. A table that would scroll takes
         the measure back to its least first (`useTableFit`). -->
    <div
        class={cn(
            '-my-1 max-w-[var(--title-measure,--spacing(50))] min-w-full overflow-hidden p-1 @xl:max-w-[var(--title-measure,--spacing(72))] @3xl:max-w-[var(--title-measure,19rem)]',
            TITLE_ALIGNMENTS[column.alignment ?? 'start'],
        )}
        data-title-measure=""
    >
        <ValueCell {...cell} />
    </div>
{:else}
    <ValueCell {...cell} />
{/if}
