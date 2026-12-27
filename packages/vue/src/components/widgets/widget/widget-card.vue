<script setup lang="ts">
import type { Widget } from '@halogenhq/core';
import type { ChartSize } from '@halogenhq/core/chart';
import { computed, ref } from 'vue';
import HeaderTools from './header-tools.vue';
import WidgetBody from './widget-body.vue';
import { showsTable } from './widget-prop';
import { WidgetFrame } from '@/components/widgets/widget-frame';

const {
    widget,
    chartSize = 'regular',
    still = false,
} = defineProps<{ widget: Widget; chartSize?: ChartSize; still?: boolean }>();

const open = ref(true);
const withData = ref(false);
// A stats overview and a table draw their own card, with the widget's heading in it.
const framed = computed(() => widget.component !== 'StatsOverviewWidget' && !showsTable(widget));
</script>

<template>
    <section :aria-label="widget.heading ?? undefined" :data-halogen-widget="widget.name" class="h-full">
        <WidgetFrame v-if="framed" :heading="widget.heading" :description="widget.description">
            <template v-if="widget.component === 'ChartWidget'" #tools>
                <HeaderTools v-model:open="open" v-model:with-data="withData" :widget="widget" />
            </template>
            <WidgetBody
                v-if="open"
                :widget="widget"
                :chart-size="chartSize"
                :with-data="withData"
                :still="still"
                framed
            />
        </WidgetFrame>
        <WidgetBody v-else :widget="widget" :chart-size="chartSize" :with-data="withData" :still="still" />
    </section>
</template>
