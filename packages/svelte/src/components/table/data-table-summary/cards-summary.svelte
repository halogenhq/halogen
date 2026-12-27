<script lang="ts">
    import type { Column, ColumnSummaries } from '@halogenhq/core';
    import { cn } from '@/lib/cn';
    import { useSummaryTexts } from './summaries';
    import SummaryItems from './summary-items.svelte';

    // Under a list's cards, or a group's, as a table's row of summaries is under its rows.
    let {
        columns,
        values,
        heading,
        withoutHeading,
        isBand,
    }: {
        columns: Column[];
        // What it sums up: the page's records, all the records, or a group's, which a group's heading above its cards
        // already shows.
        heading: string;
        withoutHeading?: boolean;
        // From edge to edge of the list's card, rather than a box among its boxes.
        isBand?: boolean;
        values: ColumnSummaries | undefined;
    } = $props();
    const textsOf = useSummaryTexts();
    const sums = $derived(columns.some((column) => textsOf(column, values).length > 0));
</script>

{#if sums}
    <section
        class={cn(
            'flex flex-wrap items-baseline justify-between gap-x-3 gap-y-1 text-sm',
            isBand ? 'border-t px-4 py-3' : 'rounded-md border px-3 py-2',
        )}
        aria-label={heading}
        aria-busy={values ? undefined : true}
    >
        {#if !withoutHeading}
            <span class="text-muted-foreground" aria-hidden="true">{heading}</span>
        {/if}
        <SummaryItems {columns} {values} />
    </section>
{/if}
