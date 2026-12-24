<script lang="ts">
    import type { ResourceRecord, SparklineColumn } from '@halogenhq/core';
    import { awaitsLazyState } from '@halogenhq/core/table';
    import { LazyPlaceholder } from '@/components/columns/placeholder';
    import SparklineFigure from './sparkline-figure.svelte';

    let { column, value, record }: { column: SparklineColumn; value: unknown; record: ResourceRecord } = $props();
</script>

{#if awaitsLazyState(column, record)}
    <LazyPlaceholder label={column.label} />
{:else}
    <SparklineFigure {value} color={column.color} placeholder={column.placeholder} class="h-5 w-24" />
{/if}
