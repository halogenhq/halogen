<script setup lang="ts">
import { trim, type Widget } from '@halogenhq/core';
import { CHART_HEIGHT, type ChartSize } from '@halogenhq/core/chart';
import { computed } from 'vue';
import LinesLoading from './lines-loading.vue';
import { showsTable } from './widget-prop';
import { SectionBody, SectionCard } from '@/components/patterns/section';
import { Skeleton } from '@/components/ui/skeleton';
import { StatsCard } from '@/components/widgets/widget-frame';
import { useTranslator } from '@/lib/i18n';

const { widget, chartSize = 'regular' } = defineProps<{ widget: Widget; chartSize?: ChartSize }>();

const t = useTranslator();
const label = computed(() => trim(t('widgets.loading', { heading: widget.heading ?? '' })));
// A widget that sets its placeholder's height holds that much room, as tall as what it shows once loaded, and a chart
// its own height, so that what follows the widget doesn't move as it shows.
const height = computed(
    () => widget.placeholderHeight ?? (widget.component === 'ChartWidget' ? CHART_HEIGHT[chartSize] : undefined),
);
</script>

<template>
    <div v-if="height !== undefined" role="status" :aria-label="label">
        <Skeleton :style="{ blockSize: `${height}px` }" />
    </div>
    <!-- A row of figures, or two on a phone, since only the data says how many there are. -->
    <div v-else-if="widget.component === 'StatsOverviewWidget'" role="status" :aria-label="label" class="@container">
        <StatsCard :heading="widget.heading" :description="widget.description">
            <Skeleton class="m-4 h-21 rounded-md @max-2xl:h-34" />
        </StatsCard>
    </div>
    <SectionCard v-else-if="showsTable(widget)">
        <SectionBody><LinesLoading :label="label" :heading="widget.heading" /></SectionBody>
    </SectionCard>
    <LinesLoading v-else :label="label" />
</template>
