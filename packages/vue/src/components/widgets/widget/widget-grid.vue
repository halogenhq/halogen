<script setup lang="ts">
import type { ResponsiveCount, Widget } from '@halogenhq/core';
import type { ChartSize } from '@halogenhq/core/chart';
import { gridItem, HIDDEN_BELOW, widgetPlaces } from '@halogenhq/core/grid';
import { computed } from 'vue';
import WidgetCard from './widget-card.vue';
import { GridLayout } from '@/components/fields/grid';
import { cn } from '@/lib/cn';

// Each widget's data is a prop of the page that loads right after it, in a group of its own, or once the widget scrolls
// into view for a chart, unless the widget is eager. A widget that a narrow grid leaves out never scrolls into view
// there, so its chart's data doesn't load.
const { widgets, columns } = defineProps<{
    widgets: Widget[];
    columns?: ResponsiveCount;
    chartSize: ChartSize;
}>();

const places = computed(() => widgetPlaces(columns, widgets));
const items = computed(() =>
    widgets.map((widget, index) => ({
        widget,
        span: gridItem(places.value.columns, { ...widget, columnSpan: places.value.spans[index] }, 1),
    })),
);
</script>

<template>
    <!-- Widgets that draw nothing, as an overview without figures does, leave no gap where they stand. -->
    <div class="not-has-[section:not(:empty)]:hidden">
        <GridLayout :columns="places.columns" class="gap-4">
            <div
                v-for="{ widget, span } in items"
                :key="widget.name"
                :class="cn('min-w-0', span.className, widget.visibleFrom && HIDDEN_BELOW[widget.visibleFrom])"
                :style="span.style"
            >
                <WidgetCard :widget="widget" :chart-size="chartSize" />
            </div>
        </GridLayout>
    </div>
</template>
