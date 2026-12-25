<script lang="ts">
// The area of a point, and of the smallest and the largest bubble, in square pixels.
const POINT = 64;
const BUBBLES: [number, number] = [40, 640];
const TICKS = 5;
</script>

<script setup lang="ts">
import {
    AXIS,
    LINE,
    TICK_GAP,
    extentOf,
    niceTicks,
    scaleOf,
    shownTicks,
    type Point,
} from '@halogenhq/core/chart-layout';
import { VisScatter, VisXYContainer } from '@unovis/vue';
import { computed, shallowRef } from 'vue';
import AxisLabel from './axis-label.vue';
import type { Hover, Tip } from './hover';
import HoverLayer from './hover-layer.vue';
import type { SizedProps } from './props';
import { plotFrame } from './use-frame';
import { useDirection, useTranslator } from '@/lib/i18n';

// A scatter's and a bubble's points, a bubble's area as large as its size.
const { data, marks, format, size, measure } = defineProps<SizedProps>();

const t = useTranslator();
const direction = useDirection();
const rtl = computed(() => direction.value === 'rtl');
const bubble = computed(() => data.type === 'bubble');

const points = computed(() => {
    const given = data.datasets.flatMap(({ points }, dataset) =>
        (points ?? []).map((point) => ({ ...point, dataset })),
    );
    const largest = Math.max(0, ...given.map(({ r }) => r ?? 0));
    return given.map((point) => {
        const share = largest > 0 ? (point.r ?? 0) / largest : 0.5;
        const area = bubble.value ? BUBBLES[0] + share * (BUBBLES[1] - BUBBLES[0]) : POINT;
        return { ...point, radius: Math.sqrt(area / Math.PI) };
    });
});
type Drawn = (typeof points.value)[number];

const layout = computed(() => {
    const across = niceTicks(extentOf(points.value.map(({ x }) => x)), TICKS, false);
    const up = niceTicks(extentOf(points.value.map(({ y }) => y)), TICKS, false);
    const beside = up.map((value) => ({ value, text: format.value(value) }));
    const side = Math.round(Math.max(...beside.map(({ text }) => measure(text)))) + TICK_GAP;
    const plot = {
        left: rtl.value ? 12 : side,
        top: 12,
        width: Math.max(0, size.width - side - 12),
        height: Math.max(0, size.height - 12 - AXIS),
    };
    const [left, right, top, bottom] = [plot.left, plot.left + plot.width, plot.top, plot.top + plot.height];
    const domain = (ticks: number[]): [number, number] => [ticks[0], ticks[ticks.length - 1]];
    const xAt = scaleOf(domain(across), rtl.value ? [right, left] : [left, right]);
    const yAt = scaleOf(domain(up), [bottom, top]);
    return {
        plot,
        right,
        bottom,
        xDomain: domain(across),
        yDomain: domain(up),
        xAt,
        yAt,
        columns: across.map(xAt),
        rows: up.map(yAt),
        beside: shownTicks(
            beside.map((tick) => ({ ...tick, at: yAt(tick.value) })),
            { length: size.height, gap: 5, sizeOf: () => LINE },
        ),
        under: shownTicks(
            across.map((value) => ({ value, text: format.number(value), at: xAt(value) })),
            { length: size.width, gap: 5, sizeOf: ({ text }) => measure(text) },
        ),
    };
});
// Unovis draws no mirrored scale, so a right-to-left page mirrors the figures instead.
const frame = computed(() => {
    const [low, high] = layout.value.xDomain;
    return {
        ...plotFrame(size, layout.value.plot),
        xDomain: rtl.value ? ([-high, -low] as [number, number]) : ([low, high] as [number, number]),
        yDomain: layout.value.yDomain,
        // Half of a point on the plot's edge lies past it.
        clipPathExtend: 16,
    };
});
const axis = computed(() =>
    rtl.value
        ? ({ x: layout.value.right + TICK_GAP, anchor: 'start' } as const)
        : ({ x: layout.value.plot.left - TICK_GAP, anchor: 'end' } as const),
);

const hover = shallowRef<Hover>();
function locate({ x, y }: Point): Hover | undefined {
    // The last one drawn lies over the others.
    for (const [row, point] of [...points.value.entries()].reverse()) {
        const place = { x: layout.value.xAt(point.x), y: layout.value.yAt(point.y) };
        if (Math.hypot(place.x - x, place.y - y) <= point.radius) return { ...place, row };
    }
    return undefined;
}
const tip = computed<Tip | undefined>(() => {
    const point = hover.value && points.value[hover.value.row];
    if (!point) return undefined;
    const color = marks[point.dataset];
    const entries = [
        { key: 'x', label: t('widgets.chart.x'), value: format.number(point.x), color },
        { key: 'y', label: t('widgets.chart.y'), value: format.value(point.y), color },
    ];
    if (bubble.value && point.r != null) {
        entries.push({
            key: 'r',
            label: t('widgets.chart.size'),
            value: format.number(point.r),
            color,
        });
    }
    return { title: data.datasets[point.dataset].label, entries };
});
</script>

<template>
    <HoverLayer v-model:hover="hover" :name="name" :plot="layout.plot" :tip="tip" :locate="locate">
        <svg direction="ltr" aria-hidden="true" class="absolute inset-0 size-full overflow-visible">
            <line
                v-for="column in layout.columns"
                :key="`column-${column}`"
                :x1="column"
                :x2="column"
                :y1="layout.plot.top"
                :y2="layout.bottom"
                class="stroke-border/50"
            />
            <line
                v-for="row in layout.rows"
                :key="`row-${row}`"
                :x1="layout.plot.left"
                :x2="layout.right"
                :y1="row"
                :y2="row"
                class="stroke-border/50"
            />
            <AxisLabel
                v-for="tick in layout.under"
                :key="`under-${tick.value}`"
                :x="tick.at"
                :y="layout.bottom + TICK_GAP"
                :text="tick.text"
                anchor="middle"
                side="under"
            />
            <AxisLabel
                v-for="tick in layout.beside"
                :key="`beside-${tick.value}`"
                :x="axis.x"
                :y="tick.at"
                :text="tick.text"
                :anchor="axis.anchor"
            />
        </svg>
        <VisXYContainer v-bind="frame" :data="points" class="absolute inset-0">
            <VisScatter
                :x="(point: Drawn) => (rtl ? -point.x : point.x)"
                :y="(point: Drawn) => point.y"
                :size="(point: Drawn) => 2 * point.radius"
                :color="(point: Drawn) => marks[point.dataset]"
                stroke-color="none"
                :stroke-width="0"
            />
        </VisXYContainer>
        <svg
            v-if="hover"
            direction="ltr"
            aria-hidden="true"
            class="pointer-events-none absolute inset-0 size-full overflow-visible"
        >
            <line :x1="hover.x" :x2="hover.x" :y1="layout.plot.top" :y2="layout.bottom" class="stroke-border" />
            <line :x1="layout.plot.left" :x2="layout.right" :y1="hover.y" :y2="hover.y" class="stroke-border" />
        </svg>
    </HoverLayer>
</template>
