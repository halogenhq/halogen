<script setup lang="ts">
import { computed, useTemplateRef } from 'vue';
import CartesianChart from './drawing/cartesian-chart.vue';
import PointsChart from './drawing/points-chart.vue';
import type { DrawingProps } from './drawing/props';
import RadarChart from './drawing/radar-chart.vue';
import SlicedChart from './drawing/sliced-chart.vue';
import { useBox } from './drawing/use-box';
import { ChartContainer } from '@/components/ui/chart';

// The registry's chart of each of the schema's types. Unovis draws the marks, but for a radar's, which it has none of.
// The axes, the tooltip and the keyboard are the drawing's own, since Unovis's neither step through the categories nor
// leave out the labels that have no room as the React renderer's do.
const props = defineProps<DrawingProps>();

const box = useTemplateRef<HTMLElement>('box');
const { size, measure } = useBox(box);
const drawing = computed(() => {
    switch (props.data.type) {
        case 'pie':
        case 'doughnut':
        case 'polarArea':
            return SlicedChart;
        case 'scatter':
        case 'bubble':
            return PointsChart;
        case 'radar':
            return RadarChart;
        default:
            return CartesianChart;
    }
});
</script>

<template>
    <!-- The ring stands in for the outline of the drawing, which the keyboard reaches. -->
    <ChartContainer
        :config="{}"
        class="aspect-auto size-full rounded-md has-focus-visible:ring-2 has-focus-visible:ring-ring"
    >
        <div ref="box" class="relative min-h-0 flex-1">
            <component :is="drawing" v-bind="props" :size="size" :measure="measure" />
        </div>
    </ChartContainer>
</template>
