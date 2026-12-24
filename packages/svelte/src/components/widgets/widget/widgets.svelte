<script lang="ts">
    import type { ResponsiveCount, Widget } from '@halogenhq/core';
    import WidgetFolding from './widget-folding.svelte';
    import WidgetGrid from './widget-grid.svelte';

    let {
        widgets,
        columns,
        aboveList,
    }: {
        widgets: Widget[];
        columns?: ResponsiveCount;
        // A list's header widgets are lower and fold behind a button, so that its records start on the first screen.
        aboveList?: boolean;
    } = $props();
</script>

{#if widgets.length > 0}
    {#if aboveList}
        <WidgetFolding {widgets}><WidgetGrid {widgets} {columns} chartSize="compact" /></WidgetFolding>
    {:else}
        <WidgetGrid {widgets} {columns} chartSize="regular" />
    {/if}
{/if}
