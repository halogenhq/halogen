<script lang="ts">
    import type { Column, ResourceRecord } from '@halogenhq/core';
    import { isDateColumn } from '@halogenhq/core/table';
    import CardCell from './card-cell.svelte';

    let { column, record }: { column: Column; record: ResourceRecord } = $props();
</script>

<span class="flex min-w-0" data-column={column.name}>
    <span class="sr-only">{`${column.label}: `}</span>
    <CardCell {column} {record} truncate={!isDateColumn(column)} />
</span>
