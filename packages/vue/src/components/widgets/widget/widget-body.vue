<script setup lang="ts">
import type { Widget } from '@halogenhq/core';
import type { ChartSize } from '@halogenhq/core/chart';
import { computed } from 'vue';
import Loading from './loading.vue';
import { Poll } from './poll';
import WidgetData from './widget-data.vue';
import { widgetProp } from './widget-prop';
import WhenShown from '@/components/when-shown.vue';

const { widget } = defineProps<{
    widget: Widget;
    chartSize: ChartSize;
    withData: boolean;
    framed?: boolean;
    // Whether it asks for its data no more than once.
    still?: boolean;
}>();
const prop = computed(() => widgetProp(widget.name));
</script>

<template>
    <Poll v-if="widget.pollingInterval != null && !still" :prop="prop" :interval="widget.pollingInterval" />
    <WhenShown v-if="widget.whenVisible" :prop="prop">
        <WidgetData :widget="widget" :prop="prop" :chart-size="chartSize" :with-data="withData" :framed="framed" />
        <template #fallback><Loading :widget="widget" :chart-size="chartSize" /></template>
    </WhenShown>
    <WidgetData v-else :widget="widget" :prop="prop" :chart-size="chartSize" :with-data="withData" :framed="framed" />
</template>
