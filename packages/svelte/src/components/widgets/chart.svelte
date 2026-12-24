<script lang="ts">
    import type { Chart } from '@halogenhq/core';
    import { isChartEmpty, type ChartSize } from '@halogenhq/core/chart';
    import EmptyState from '@/components/patterns/empty-state.svelte';
    import { ScrollArea } from '@/components/ui/scroll-area';
    import WidgetEmptyStateView from '@/components/widgets/stats-overview/widget-empty-state-view.svelte';
    import { useTranslator } from '@/lib/i18n';
    import ChartFigure from './chart/chart-figure.svelte';
    import PointsTable from './chart/points-table.svelte';
    import ValuesTable from './chart/values-table.svelte';

    // Its table of values is assistive technology's way to what the drawing shows, and the keyboard's to a chart that has no
    // categories to step through.
    let {
        data,
        size = 'regular',
        colorsGroups = false,
        withData = false,
        heading,
    }: {
        data: Chart;
        heading?: string | null;
        size?: ChartSize;
        // One series over the groups of a column, rather than over time, colours each group's bar, as a pie its slices.
        colorsGroups?: boolean;
        // Whether the values show under the drawing. The toggle and the legend are on the title's line.
        withData?: boolean;
    } = $props();

    const t = useTranslator();
    const hasPoints = $derived(data.type === 'scatter' || data.type === 'bubble');
</script>

{#if !isChartEmpty(data)}
    <div class="flex flex-col gap-3">
        <ChartFigure {data} {heading} {size} {colorsGroups} />
        <!-- Many rows scroll here, rather than stretch the widgets beside the chart. -->
        {#if withData}
            <ScrollArea
                class="flex max-h-64 flex-col"
                role="group"
                aria-label={t('widgets.chart.values', { heading: heading || t('widgets.chart.unnamed') })}
            >
                {#if hasPoints}
                    <PointsTable {data} caption={heading} />
                {:else}
                    <ValuesTable {data} caption={heading} />
                {/if}
            </ScrollArea>
        {/if}
    </div>
{:else if data.emptyState}
    <WidgetEmptyStateView state={data.emptyState} />
{:else}
    <EmptyState size="compact" title={t('widgets.empty')} titleAs="p" />
{/if}
