<script setup lang="ts">
import { VisArea, VisXYContainer } from '@unovis/vue';
import { computed } from 'vue';
import type { CartesianLayout } from './cartesian-layout';
import { CURVES, type Curve } from './curves';
import type { Size } from './scale';
import { usePointFrame } from './use-frame';

const { layout, size, rtl, marks } = defineProps<{
    curve: Curve;
    layout: CartesianLayout;
    size: Size;
    rtl: boolean;
    marks: string[];
}>();

type Place = { row: number; from: number; to: number };

const { frame, place } = usePointFrame(() => ({ size, layout, rtl }));
// An area runs over the buckets of its own: Unovis would draw a missing figure as a zero.
const areas = computed(() =>
    layout.series.map(({ key, index, isProgress, spans }) => ({
        key,
        places: spans.flatMap((span, row): Place[] => (span ? [{ row, ...span }] : [])),
        color: marks[index],
        opacity: isProgress ? 0 : 0.4,
        dash: isProgress ? [4, 4] : undefined,
    })),
);
</script>

<template>
    <!-- Unovis draws them in the order in which they mount. -->
    <VisXYContainer
        v-bind="frame"
        :key="areas.map(({ key }) => key).join()"
        class="absolute inset-0 [--vis-area-hover-fill-opacity:1]"
    >
        <VisArea
            v-for="area in areas"
            :key="area.key"
            :data="area.places"
            :x="({ row }: Place) => place(row)"
            :y="({ from, to }: Place) => to - from"
            :baseline="({ from }: Place) => from"
            :color="area.color"
            :opacity="area.opacity"
            line
            :line-width="1"
            :line-dash-array="() => area.dash"
            :curve-type="CURVES[curve]"
        />
    </VisXYContainer>
</template>
