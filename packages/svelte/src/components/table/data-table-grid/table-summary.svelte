<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';

    // The rows of summaries load with the first list whose columns summarize their values.
    const DataTableSummary = lazyPart(
        () => import('@/components/table/data-table-summary/data-table-summary.svelte'),
        'DataTableSummary',
    );
</script>

<script lang="ts">
    import type { Column } from '@halogenhq/core';
    import { getContext } from 'svelte';
    import Suspense from '@/components/suspense.svelte';
    import type { FooterSummaries, SummaryCell } from '@/components/table/data-table-summary/summaries';
    import { SUMMARIES } from '@/components/table/late-props';

    let { cells, schemaColumns, label }: { cells: SummaryCell[]; schemaColumns: Map<string, Column>; label: string } =
        $props();
    const summaries = getContext<() => FooterSummaries | null | undefined>(SUMMARIES);
    const shown = $derived(summaries?.());
</script>

{#if shown}
    <Suspense>
        <DataTableSummary {cells} {schemaColumns} {label} summaries={shown} />
        {#snippet failed()}{/snippet}
    </Suspense>
{/if}
