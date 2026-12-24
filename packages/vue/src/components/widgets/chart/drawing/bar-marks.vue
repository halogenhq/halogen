<script lang="ts">
// The widest bar, in pixels, and the widest that says its total.
const WIDEST = 64;
const WIDEST_TOTAL = 56;
const RADIUS = 4;
</script>

<script setup lang="ts">
import { seriesKey, type CartesianShape, type ChartRow } from '@halogenhq/core/chart-shape';
import { Orientation } from '@unovis/ts';
import { VisGroupedBar, VisStackedBar, VisXYContainer } from '@unovis/vue';
import { computed } from 'vue';
import { barPlaces, type CartesianLayout } from './cartesian-layout';
import type { Size } from './scale';
import { plotFrame } from './use-frame';

const { shape, layout, size, rtl, marks, withTotals } = defineProps<{
    shape: CartesianShape;
    layout: CartesianLayout;
    size: Size;
    rtl: boolean;
    marks: string[];
    withTotals: boolean;
}>();

const isStacked = computed(() => shape.stacked || withTotals);
// Unovis draws a mirrored scale's bars wrong, so a right-to-left page mirrors the places, and the values of horizontal
// bars. It counts the rows of those from the bottom.
const isMirrored = computed(() => shape.horizontal && rtl);
const place = ({ row }: ChartRow) => (shape.horizontal || rtl ? shape.rows.length - 1 - row : row);

const frame = computed(() => {
    const categories: [number, number] = [-0.5, shape.rows.length - 0.5];
    const [low, high] = layout.domain;
    const values: [number, number] = isMirrored.value ? [-high, -low] : [low, high];
    return {
        ...plotFrame(size, layout.plot),
        xDomain: shape.horizontal ? values : categories,
        yDomain: shape.horizontal ? categories : values,
        clipPathExtend: 0,
    };
});

const bars = computed(() => {
    const count = isStacked.value ? 1 : layout.series.length;
    const { width, step } = barPlaces(layout.band, count, withTotals ? WIDEST_TOTAL : WIDEST);
    const padding = (step - width) / step;
    return isStacked.value ? { barWidth: width } : { groupWidth: step * (count + padding), barPadding: padding };
});

const figures = computed(() =>
    layout.series.map((_, index) => (row: ChartRow) => {
        const value = row[seriesKey(index)] as number | undefined;
        return value === undefined ? undefined : isMirrored.value ? -value : value;
    }),
);

// Unovis rounds the far end of a bar alone, so the bar is clipped: at every corner, or at those of its whole stack. One
// that says its total is a pixel smaller on each side too, which parts it from the next of its stack.
function clipOf(row: number, index: number) {
    if (withTotals) return `inset(1px round ${RADIUS - 1}px)`;
    if (!isStacked.value) return `inset(0 round ${RADIUS}px)`;
    const ends = layout.series.flatMap(({ spans }) => (spans[row] ? [spans[row].from, spans[row].to] : []));
    const span = layout.series[index].spans[row];
    if (!span) return undefined;
    const far = Math.max(span.from, span.to) === Math.max(...ends) ? `${RADIUS}px` : '0';
    const near = Math.min(span.from, span.to) === Math.min(...ends) ? `${RADIUS}px` : '0';
    if (!shape.horizontal) return `inset(0 round ${far} ${far} ${near} ${near})`;
    const [left, right] = isMirrored.value ? [far, near] : [near, far];
    return `inset(0 round ${left} ${right} ${right} ${left})`;
}

const style = (row: ChartRow, index = 0) => ({ clipPath: clipOf(row.row, index), opacity: row.fillOpacity ?? 1 });
const color = (row: ChartRow, index = 0) => row.fill ?? marks[index];
</script>

<template>
    <VisXYContainer v-bind="frame" :key="String(isStacked)" :data="shape.rows" class="absolute inset-0">
        <component
            :is="isStacked ? VisStackedBar : VisGroupedBar"
            v-bind="bars"
            :x="place"
            :y="figures"
            :color="color"
            :bar-style="style"
            :rounded-corners="false"
            :orientation="shape.horizontal ? Orientation.Horizontal : Orientation.Vertical"
        />
    </VisXYContainer>
</template>
