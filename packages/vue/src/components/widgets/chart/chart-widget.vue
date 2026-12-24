<script setup lang="ts">
import type { Chart } from '@halogenhq/core';
import { isChartEmpty, type ChartSize } from '@halogenhq/core/chart';
import { computed } from 'vue';
import ChartFigure from './chart-figure.vue';
import PointsTable from './points-table.vue';
import ValuesTable from './values-table.vue';
import EmptyState from '@/components/patterns/empty-state.vue';
import { ScrollArea } from '@/components/ui/scroll-area';
import { WidgetEmptyStateView } from '@/components/widgets/stats-overview';
import { useTranslator } from '@/lib/i18n';

// Its table of values is assistive technology's way to what the drawing shows, and the keyboard's to a chart that has no
// categories to step through.
const {
    data,
    size = 'regular',
    colorsGroups = false,
    withData = false,
} = defineProps<{
    data: Chart;
    heading?: string | null;
    size?: ChartSize;
    // One series over the groups of a column, rather than over time, colours each group's bar, as a pie its slices.
    colorsGroups?: boolean;
    // Whether the values show under the drawing. The toggle and the legend are on the title's line.
    withData?: boolean;
}>();

const t = useTranslator();
const hasPoints = computed(() => data.type === 'scatter' || data.type === 'bubble');
</script>

<template>
    <div v-if="!isChartEmpty(data)" class="flex flex-col gap-3">
        <ChartFigure :data="data" :heading="heading" :size="size" :colors-groups="colorsGroups" />
        <!-- Many rows scroll here, rather than stretch the widgets beside the chart. -->
        <ScrollArea
            v-if="withData"
            role="group"
            :aria-label="t('widgets.chart.values', { heading: heading || t('widgets.chart.unnamed') })"
            class="flex max-h-64 flex-col"
        >
            <PointsTable v-if="hasPoints" :data="data" :caption="heading" />
            <ValuesTable v-else :data="data" :caption="heading" />
        </ScrollArea>
    </div>
    <WidgetEmptyStateView v-else-if="data.emptyState" :state="data.emptyState" />
    <EmptyState v-else size="compact" :title="t('widgets.empty')" title-as="p" />
</template>
