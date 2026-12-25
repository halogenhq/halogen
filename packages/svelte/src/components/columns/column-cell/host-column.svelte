<script lang="ts">
    import { cellState, type CustomColumn, type ResourceRecord } from '@halogenhq/core';
    import { awaitsLazyState } from '@halogenhq/core/table';
    import CellDescription from '@/components/columns/cell-description.svelte';
    import CellLink, { type CellLinkSnippet } from '@/components/columns/cell-link.svelte';
    import { LazyPlaceholder } from '@/components/columns/placeholder';
    import ValueTip from '@/components/columns/value-tip.svelte';
    import HostComponent from '@/components/host-component.svelte';

    let {
        column,
        value,
        record,
        description,
        link,
    }: {
        column: CustomColumn;
        value: unknown;
        record: ResourceRecord;
        description?: string;
        link?: CellLinkSnippet;
    } = $props();
    const tooltip = $derived(cellState(record, column.name)?.tooltip ?? column.tooltip);
</script>

{#if awaitsLazyState(column, record)}
    <LazyPlaceholder label={column.label} />
{:else}
    <CellDescription text={description}>
        <CellLink {link}>
            <ValueTip text={tooltip} inLink class="relative hit-area cursor-default text-start">
                <HostComponent name={column.component} props={{ column, props: column.props, value, record }} />
            </ValueTip>
        </CellLink>
    </CellDescription>
{/if}
