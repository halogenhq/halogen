<script lang="ts">
    import type { Widget } from '@halogenhq/core';
    import type { ChartSize } from '@halogenhq/core/chart';
    import WhenShown from '@/components/when-shown.svelte';
    import Loading from './loading.svelte';
    import Poll from './poll.svelte';
    import WidgetData from './widget-data.svelte';
    import { widgetProp } from './widget-prop';

    let {
        widget,
        chartSize,
        withData,
        framed,
        still = false,
    }: {
        widget: Widget;
        chartSize: ChartSize;
        withData: boolean;
        framed?: boolean;
        // Whether it asks for its data no more than once.
        still?: boolean;
    } = $props();
    const prop = $derived(widgetProp(widget.name));
</script>

{#if widget.pollingInterval != null && !still}
    <Poll {prop} interval={widget.pollingInterval} />
{/if}
{#if widget.whenVisible}
    <WhenShown {prop}>
        <WidgetData {widget} {prop} {chartSize} {withData} {framed} />
        {#snippet fallback()}
            <Loading {widget} {chartSize} />
        {/snippet}
    </WhenShown>
{:else}
    <WidgetData {widget} {prop} {chartSize} {withData} {framed} />
{/if}
