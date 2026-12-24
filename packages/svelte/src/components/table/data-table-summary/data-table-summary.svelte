<script lang="ts">
    import type { Column } from '@halogenhq/core';
    import { TableFooter } from '@/components/ui/table';
    import { useTranslator } from '@/lib/i18n';
    import DataTableSummaryRow from './data-table-summary-row.svelte';
    import type { FooterSummaries, SummaryCell } from './summaries';

    let {
        cells,
        schemaColumns,
        summaries,
        label,
    }: { cells: SummaryCell[]; schemaColumns: Map<string, Column>; summaries: FooterSummaries; label: string } =
        $props();
    const t = useTranslator();
</script>

<TableFooter class="bg-card">
    {#if summaries.page}
        <DataTableSummaryRow {cells} {schemaColumns} heading={t('table.summary.page')} values={summaries.page} />
    {/if}
    {#if summaries.all !== null}
        <DataTableSummaryRow
            {cells}
            {schemaColumns}
            heading={t('table.summary.all', { label })}
            values={summaries.all}
        />
    {/if}
</TableFooter>
