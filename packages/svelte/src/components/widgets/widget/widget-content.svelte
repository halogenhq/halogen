<script module lang="ts">
    import { lazyPart } from '@/lib/lazy';
    import { chunks } from '@/lib/page-chunks';

    const StatsOverviewWidget = lazyPart(chunks.statsOverview, 'StatsOverviewWidget');
    const ChartWidget = lazyPart(chunks.chart, 'ChartWidget');
    const TableWidget = lazyPart(chunks.tableWidget, 'TableWidget');
</script>

<script lang="ts">
    import type { Chart, StatsOverview, TableWidgetData, Widget } from '@halogenhq/core';
    import type { ChartSize } from '@halogenhq/core/chart';
    import HostComponent from '@/components/host-component.svelte';
    import Suspense from '@/components/suspense.svelte';
    import Loading from './loading.svelte';
    import { showsTable } from './widget-prop';

    let {
        widget,
        prop,
        data,
        chartSize,
        withData,
    }: {
        widget: Widget;
        prop: string;
        data: unknown;
        chartSize: ChartSize;
        withData: boolean;
    } = $props();
</script>

{#if widget.component === 'StatsOverviewWidget'}
    <Suspense>
        <StatsOverviewWidget
            data={data as StatsOverview}
            name={widget.name}
            {prop}
            heading={widget.heading}
            description={widget.description}
        />
        {#snippet fallback()}
            <Loading {widget} />
        {/snippet}
    </Suspense>
{:else if widget.component === 'ChartWidget'}
    <Suspense>
        <ChartWidget data={data as Chart} heading={widget.heading} size={chartSize} {withData} />
        {#snippet fallback()}
            <Loading {widget} {chartSize} />
        {/snippet}
    </Suspense>
{:else if showsTable(widget)}
    <Suspense>
        <TableWidget
            data={data as TableWidgetData}
            name={widget.name}
            {prop}
            heading={widget.heading}
            description={widget.description}
        />
        {#snippet fallback()}
            <Loading {widget} />
        {/snippet}
    </Suspense>
{:else}
    <HostComponent name={widget.component} props={{ widget, props: data }}>
        {#snippet fallback()}
            <Loading {widget} />
        {/snippet}
    </HostComponent>
{/if}
