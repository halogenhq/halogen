<script lang="ts">
    import { cellState, type IconColumn, type ResourceRecord } from '@halogenhq/core';
    import { Placeholder } from '@/components/columns/placeholder';
    import ValueTip from '@/components/columns/value-tip.svelte';
    import { cn } from '@/lib/cn';
    import IconValue from './icon-value.svelte';

    // What the record's row carries for the cell (`cellState`) gives a single value an icon, a color or a tooltip of its
    // own. Inside the row's link (`linked`), the icon itself shows the tooltip.
    let {
        column,
        value,
        record,
        linked = false,
    }: { column: IconColumn; value: unknown; record: ResourceRecord; linked?: boolean } = $props();
    const own = $derived(cellState(record, column.name));
    const items = $derived(Array.isArray(value) && !column.boolean ? value : null);
</script>

{#if items?.length === 0}
    <Placeholder />
{:else if items}
    <span class={cn('inline-flex items-center gap-1', column.wrap && 'flex-wrap')}>
        {#each items as item, index (index)}<IconValue format={column} value={item} />{/each}
    </span>
{:else}
    <ValueTip type="label" text={own?.tooltip} inLink={linked} class="inline-flex cursor-default">
        <IconValue format={column} {value} {own} />
    </ValueTip>
{/if}
