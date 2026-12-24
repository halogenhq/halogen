<script module lang="ts">
    import type { ContainerSize, ResponsiveCount } from '@halogenhq/core';

    // A page's header or footer widgets carry no columns of their own: as many of two as keep 14rem each, as the
    // dashboard's are unless it sets them.
    const PAGE_COLUMNS: ResponsiveCount = { default: 1, md: 2 };

    // Hides a widget in a grid narrower than the container size from which it shows.
    const HIDDEN_BELOW: Record<ContainerSize, string> = {
        xs: '@max-xs:hidden',
        sm: '@max-sm:hidden',
        md: '@max-md:hidden',
        lg: '@max-lg:hidden',
        xl: '@max-xl:hidden',
        '2xl': '@max-2xl:hidden',
        '3xl': '@max-3xl:hidden',
        '4xl': '@max-4xl:hidden',
        '5xl': '@max-5xl:hidden',
        '6xl': '@max-6xl:hidden',
        '7xl': '@max-7xl:hidden',
    };
</script>

<script lang="ts">
    import type { Widget } from '@halogenhq/core';
    import type { ChartSize } from '@halogenhq/core/chart';
    import { fillingSpans, gridColumns, gridItem } from '@halogenhq/core/grid';
    import { GridLayout } from '@/components/fields/grid';
    import { cn } from '@/lib/cn';
    import { styleOf } from '@/lib/style';
    import WidgetCard from './widget-card.svelte';

    // Each widget's data is a prop of the page that loads right after it, in a group of its own, or once the widget scrolls
    // into view for a chart, unless the widget is eager. A widget that a narrow grid leaves out never scrolls into view
    // there, so its chart's data doesn't load.
    let {
        widgets,
        columns = PAGE_COLUMNS,
        chartSize,
    }: { widgets: Widget[]; columns?: ResponsiveCount; chartSize: ChartSize } = $props();

    const tracks = $derived(gridColumns(columns));
    const items = $derived.by(() => {
        // A widget that a row would hold alone takes the row, rather than leave half of it empty.
        const spans = fillingSpans(tracks, widgets, 1);
        return widgets.map((widget, index) => ({
            widget,
            span: gridItem(tracks, { ...widget, columnSpan: spans[index] }, 1),
        }));
    });
</script>

<!-- Widgets that draw nothing, as an overview without figures does, leave no gap where they stand. -->
<div class="not-has-[section:not(:empty)]:hidden">
    <GridLayout class="gap-4" columns={tracks}>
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
