<script setup lang="ts">
import type { ChartRow } from '@halogenhq/core/chart-shape';
import { VisLine, VisXYContainer } from '@unovis/vue';
import { computed } from 'vue';
import type { CartesianLayout } from './cartesian-layout';
import { CURVES, type Curve } from './curves';
import type { Size } from './scale';
import { usePointFrame } from './use-frame';

const { rows, layout, size, rtl, marks } = defineProps<{
    rows: ChartRow[];
    curve: Curve;
    layout: CartesianLayout;
    size: Size;
    rtl: boolean;
    marks: string[];
}>();

const { frame, place } = usePointFrame(() => ({ size, layout, rtl }));
const values = computed(() =>
    layout.series.map(
        ({ key }) =>
            (row: ChartRow) =>
                row[key] as number | undefined,
    ),
);
const colors = computed(() => layout.series.map(({ index }) => marks[index]));
const dashes = computed(() => layout.series.map(({ isProgress }) => (isProgress ? [4, 4] : undefined)));
</script>

<template>
    <VisXYContainer v-bind="frame" :data="rows" class="absolute inset-0">
        <VisLine
            :x="(row: ChartRow) => place(row.row)"
            :y="values"
            :color="colors"
            :line-width="2"
            :line-dash-array="(_: ChartRow[], index?: number) => dashes[index ?? 0]"
            :curve-type="CURVES[curve]"
        />
    </VisXYContainer>
</template>
