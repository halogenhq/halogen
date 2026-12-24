<script lang="ts">
    import type { Column, IconColumn } from '@halogenhq/core';
    import type { SummaryText } from '@halogenhq/core/table';
    import { IconValue } from '@/components/columns/icon-column';

    // A count of an icon column's icons shows each value's icon beside its count, each icon named by its value's label.
    let { column, text }: { column: Column; text: SummaryText } = $props();
    const format = $derived({ ...(column as IconColumn), size: 'sm' as const, iconOnly: true });
</script>

{#if !text.icons}
    {text.value}
{:else}
    <span class="inline-flex flex-wrap items-baseline gap-x-3 gap-y-1">
        <!-- The count sets the baseline, which its icon would set at its own foot. -->
        {#each text.icons as icon, index (index)}
            <span class="inline-flex items-baseline gap-1">
                <span class="inline-flex self-center"><IconValue {format} value={icon.value} /></span>
                <span>{icon.count}</span>
            </span>
        {/each}
    </span>
{/if}
