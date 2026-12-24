<script lang="ts">
    import type { Column, ColumnSummaries } from '@halogenhq/core';
    import { summarizers } from '@halogenhq/core/table';
    import { CELL } from '@/components/table/data-table-cells';
    import { Skeleton } from '@/components/ui/skeleton';
    import { TableCell, TableHead, TableRow } from '@/components/ui/table';
    import { cn } from '@/lib/cn';
    import { useSummaryTexts, type SummaryCell } from './summaries';
    import SummaryValue from './summary-value.svelte';

    // Headed by what it sums up, from the table's first column to the first that summarizes. The cells before the columns,
    // such as the selection's, stay empty: a heading in one would widen it on every row.
    let {
        cells,
        schemaColumns,
        values,
        heading,
    }: {
        cells: SummaryCell[];
        schemaColumns: Map<string, Column>;
        // What the row sums up: the page's records, all the records, or a group's.
        heading: string;
        values: ColumnSummaries | undefined;
    } = $props();
    const textsOf = useSummaryTexts();
    const headingId = $props.id();
    const start = $derived(cells.findIndex((cell) => schemaColumns.has(cell.id)));
    const first = $derived(cells.findIndex((cell) => summarizers(schemaColumns.get(cell.id)).length > 0));
    const summed = $derived(
        cells.slice(first).map(({ id, props }, index) => {
            const column = schemaColumns.get(id);
            // A table whose first column summarizes heads the row in that column's cell.
            const isHead = first === start && index === 0;
            return { id, props, column, isHead, texts: column ? textsOf(column, values) : [] };
        }),
    );
</script>

<TableRow class="hover:bg-transparent" aria-busy={values ? undefined : true}>
    {#each cells.slice(0, start) as { id, props } (id)}
        <TableCell {...props} />
    {/each}
    {#if first > start}
        <TableHead class={cn(CELL, 'text-muted-foreground')} scope="row" colspan={first - start}>{heading}</TableHead>
    {/if}
    {#each summed as { id, props, column, isHead, texts } (id)}
        {#snippet body()}
            {#if isHead}
                <span class="text-muted-foreground" id={headingId}>{heading}</span>
            {/if}
            {#each texts as text (text.key)}
                <div class="whitespace-nowrap">
                    <span class="me-1.5 font-normal text-muted-foreground">{text.label}</span><span
                        class="tabular-nums"
                    >
                        {#if values}
                            <SummaryValue column={column!} {text} />
                        {:else}
                            <Skeleton class="inline-block h-4 w-16 align-middle" aria-hidden="true" />
                        {/if}
                    </span>
                </div>
            {/each}
        {/snippet}
        {#if isHead}
            <TableHead scope="row" aria-labelledby={headingId} {...props} class={cn(props.class, 'h-auto py-2')}>
                {@render body()}
            </TableHead>
        {:else}
            <TableCell {...props}>{@render body()}</TableCell>
        {/if}
    {/each}
</TableRow>
