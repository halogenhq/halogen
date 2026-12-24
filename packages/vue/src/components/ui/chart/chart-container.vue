<script setup lang="ts">
import { computed, provide, useId, type HTMLAttributes } from 'vue';
import { cn } from '@/lib/cn';
import ChartStyle from './chart-style.vue';
import { CHART_CONTEXT, type ChartConfig } from './context';

const {
    id,
    config,
    cursor = false,
    class: className,
} = defineProps<{
    id?: string;
    config: ChartConfig;
    cursor?: boolean;
    class?: HTMLAttributes['class'];
}>();

const uniqueId = useId();
const chartId = computed(() => `chart-${id ?? uniqueId.replace(/:/g, '')}`);

provide(CHART_CONTEXT, { config: computed(() => config) });

const classes =
    'flex aspect-video w-full flex-col justify-center text-xs [&_.tick_line]:stroke-border/50! [&_.tick_text]:fill-muted-foreground! [&_[data-vis-single-container]]:size-full [&_[data-vis-xy-container]]:size-full';
</script>

<template>
    <div
        data-slot="chart"
        :data-chart="chartId"
        :class="cn(classes, className)"
        :style="{
            '--vis-tooltip-padding': '0px',
            '--vis-tooltip-background-color': 'transparent',
            '--vis-tooltip-border-color': 'transparent',
            '--vis-tooltip-text-color': 'none',
            '--vis-tooltip-shadow-color': 'none',
            '--vis-tooltip-backdrop-filter': 'none',
            '--vis-crosshair-circle-stroke-color': '#0000',
            '--vis-crosshair-line-stroke-width': cursor ? '1px' : '0px',
            '--vis-font-family': 'var(--font-sans)',
        }"
    >
        <ChartStyle :id="chartId" :config="config" />
        <slot :id="chartId" :config="config" />
    </div>
</template>
