<script lang="ts">
    import type { Column, ColumnSummaries } from '@halogenhq/core';
    import SummaryItems from './summary-items.svelte';

    // At the end of a group's heading, for a group that is collapsed or sums up a single column.
    let {
        columns,
        values,
        class: className,
    }: { columns: Column[]; values: ColumnSummaries; class?: string } = $props();
</script>

<SummaryItems class={className} {columns} {values} />
