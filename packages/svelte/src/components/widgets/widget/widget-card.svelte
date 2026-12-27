<script lang="ts">
    import type { Widget } from '@halogenhq/core';
    import type { ChartSize } from '@halogenhq/core/chart';
    import { WidgetFrame } from '@/components/widgets/widget-frame';
    import HeaderTools from './header-tools.svelte';
    import WidgetBody from './widget-body.svelte';
    import { showsTable } from './widget-prop';

    let {
        widget,
        chartSize = 'regular',
        still = false,
    }: { widget: Widget; chartSize?: ChartSize; still?: boolean } = $props();

    let open = $state(true);
    let withData = $state(false);
    // A stats overview and a table draw their own card, with the widget's heading in it.
    const framed = $derived(widget.component !== 'StatsOverviewWidget' && !showsTable(widget));
</script>

{#snippet tools()}<HeaderTools bind:open bind:withData {widget} />{/snippet}

<section class="h-full" aria-label={widget.heading ?? undefined} data-halogen-widget={widget.name}>
    {#if framed}
        <WidgetFrame
            heading={widget.heading}
            description={widget.description}
            tools={widget.component === 'ChartWidget' ? tools : undefined}
        >
            {#if open}
                <WidgetBody {widget} {chartSize} {withData} {still} framed />
            {/if}
        </WidgetFrame>
    {:else}
        <WidgetBody {widget} {chartSize} {withData} {still} />
    {/if}
</section>
