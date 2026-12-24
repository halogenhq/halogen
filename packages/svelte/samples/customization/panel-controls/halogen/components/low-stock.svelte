<script lang="ts">
    import type { CustomWidgetProps } from '@halogenhq/core';
    import { ActionButton, Section, StatusBadge } from '@halogenhq/svelte';

    type LowStockData = { products: { name: string; units: number }[] };

    let { data }: CustomWidgetProps<LowStockData> = $props();
</script>

<Section title="Low stock">
    {#snippet actions()}<ActionButton view="link">Order more</ActionButton>{/snippet}
    <ul>
        {#each data.products as { name, units } (name)}
            <li>{name} <StatusBadge color="warning">{units}</StatusBadge></li>
        {/each}
    </ul>
</Section>
