<script lang="ts">
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const StatsOverviewWidget = lazyPart(chunks.statsOverview);
const ChartWidget = lazyPart(chunks.chart);
const TableWidget = lazyPart(chunks.tableWidget);
</script>

<script setup lang="ts">
import type { Chart, StatsOverview, TableWidgetData, Widget } from '@halogenhq/core';
import type { ChartSize } from '@halogenhq/core/chart';
import Loading from './loading.vue';
import { showsTable } from './widget-prop';
import HostComponent from '@/components/host-component.vue';
import PartSuspense from '@/components/suspense.vue';

defineProps<{
    widget: Widget;
    prop: string;
    data: unknown;
    chartSize: ChartSize;
    withData: boolean;
}>();
</script>

<template>
    <PartSuspense v-if="widget.component === 'StatsOverviewWidget'">
        <StatsOverviewWidget
            :data="data as StatsOverview"
            :name="widget.name"
            :prop="prop"
            :heading="widget.heading"
            :description="widget.description"
        />
        <template #fallback><Loading :widget="widget" /></template>
    </PartSuspense>
    <PartSuspense v-else-if="widget.component === 'ChartWidget'">
        <ChartWidget :data="data as Chart" :heading="widget.heading" :size="chartSize" :with-data="withData" />
        <template #fallback><Loading :widget="widget" :chart-size="chartSize" /></template>
    </PartSuspense>
    <PartSuspense v-else-if="showsTable(widget)">
        <TableWidget
            :data="data as TableWidgetData"
            :name="widget.name"
            :prop="prop"
            :heading="widget.heading"
            :description="widget.description"
        />
        <template #fallback><Loading :widget="widget" /></template>
    </PartSuspense>
    <HostComponent v-else :name="widget.component" :props="{ widget, props: data }">
        <template #fallback><Loading :widget="widget" /></template>
    </HostComponent>
</template>
