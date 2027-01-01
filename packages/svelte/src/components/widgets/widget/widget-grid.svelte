<script lang="ts">
    import type { ResponsiveCount, Widget } from '@halogenhq/core';
    import type { ChartSize } from '@halogenhq/core/chart';
    import { gridItem, HIDDEN_BELOW, widgetPlaces } from '@halogenhq/core/grid';
    import { GridLayout } from '@/components/fields/grid';
    import { cn } from '@/lib/cn';
    import { styleOf } from '@/lib/style';
    import WidgetCard from './widget-card.svelte';

    // Each widget's data is a prop of the page that loads right after it, in a group of its own, or once the widget scrolls
    // into view for a chart, unless the widget is eager. A widget that a narrow grid leaves out never scrolls into view
    // there, so its chart's data doesn't load.
    let { widgets, columns, chartSize }: { widgets: Widget[]; columns?: ResponsiveCount; chartSize: ChartSize } =
        $props();

    const places = $derived(widgetPlaces(columns, widgets));
    const items = $derived(
        widgets.map((widget, index) => ({
            widget,
            span: gridItem(places.columns, { ...widget, columnSpan: places.spans[index] }, 1),
        })),
    );
</script>

<!-- Widgets that draw nothing, as an overview without figures does, leave no gap where they stand. -->
<div class="not-has-[section:not(:empty)]:hidden">
    <GridLayout class="gap-4" columns={places.columns}>
        {#each items as { widget, span } (widget.name)}
            <div
                class={cn('min-w-0', span.className, widget.visibleFrom && HIDDEN_BELOW[widget.visibleFrom])}
                style={styleOf(span.style)}
            >
                <WidgetCard {widget} {chartSize} />
            </div>
        {/each}
    </GridLayout>
</div>
