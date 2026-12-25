<script lang="ts">
const MARGIN = 5;
const TICKS = 5;
const LABEL_GAP = 8;
const COS_45 = Math.cos(Math.PI / 4);
</script>

<script setup lang="ts">
import { anchorBeside, extentOf, niceTicks, onCircle, scaleOf, type Point } from '@halogenhq/core/chart-layout';
import { radarRows, seriesKey } from '@halogenhq/core/chart-shape';
import { computed, shallowRef } from 'vue';
import AxisLabel from './axis-label.vue';
import type { Hover, Tip } from './hover';
import HoverLayer from './hover-layer.vue';
import type { SizedProps } from './props';

// The radar's rings and spokes, without the values along them.
const { data, marks, format, size } = defineProps<SizedProps>();

const rows = computed(() => radarRows(data));
const center = computed(() => ({ x: size.width / 2, y: size.height / 2 }));
const plot = computed(() => ({
    left: MARGIN,
    top: MARGIN,
    width: Math.max(0, size.width - 2 * MARGIN),
    height: Math.max(0, size.height - 2 * MARGIN),
}));
const radius = computed(() => (Math.min(plot.value.width, plot.value.height) / 2) * 0.8);
const turn = computed(() => (2 * Math.PI) / rows.value.length);
const ticks = computed(() => niceTicks(extentOf(data.datasets.flatMap(({ data }) => data ?? [])), TICKS, false));
const reachOf = computed(() => scaleOf([ticks.value[0], ticks.value[ticks.value.length - 1]], [0, radius.value]));
const at = (row: number, reach: number) => onCircle(center.value, reach, row * turn.value);
const joined = (points: Point[]) => points.map(({ x, y }) => `${x},${y}`).join(' ');

const rings = computed(() =>
    ticks.value.map((tick) => joined(rows.value.map(({ row }) => at(row, reachOf.value(tick))))),
);
const shapes = computed(() =>
    data.datasets.map((_, index) => {
        const points = rows.value.flatMap((row) => {
            const value = row[seriesKey(index)] as number | undefined;
            return value === undefined ? [] : [{ row: row.row, ...at(row.row, reachOf.value(value)) }];
        });
        return { points, path: joined(points), color: marks[index] };
    }),
);
const labels = computed(() =>
    data.labels.map((label, row) => {
        const place = at(row, radius.value + LABEL_GAP);
        const height = Math.cos(row * turn.value);
        const isBeside = Math.abs(Math.sin(row * turn.value)) > COS_45 + 1e-6;
        const side = isBeside ? 'beside' : height > 0 ? 'above' : 'under';
        return {
            ...place,
            side,
            anchor: anchorBeside(place.x, center.value.x),
            text: format.label(label),
        } as const;
    }),
);

const hover = shallowRef<Hover>();
const hoverOf = (row: number): Hover => ({ row, ...at(row, radius.value / 2) });
function locate({ x, y }: Point): Hover | undefined {
    const [dx, dy] = [x - center.value.x, y - center.value.y];
    if (Math.hypot(dx, dy) > radius.value) return undefined;
    const angle = (Math.atan2(dx, -dy) + 2 * Math.PI) % (2 * Math.PI);
    return { row: Math.round(angle / turn.value) % rows.value.length, x, y };
}
const cursor = computed(() => hover.value && at(hover.value.row, radius.value));
const active = computed(() =>
    shapes.value.flatMap(({ points, color }) =>
        points.filter(({ row }) => row === hover.value?.row).map((point) => ({ ...point, color })),
    ),
);
const tip = computed<Tip | undefined>(() => {
    const values = hover.value && rows.value[hover.value.row];
    if (!values) return undefined;
    const entries = data.datasets.flatMap(({ label }, index) => {
        const value = values[seriesKey(index)];
        return value === undefined
            ? []
            : [{ key: seriesKey(index), label, value: format.value(value), color: marks[index] }];
    });
    return { title: format.longLabel(data.labels[values.row]), entries };
});
</script>

<template>
    <HoverLayer
        v-model:hover="hover"
        :name="name"
        :plot="plot"
        :tip="tip"
        :locate="locate"
        :rows="rows.length"
        :hover-of="hoverOf"
    >
        <svg direction="ltr" aria-hidden="true" class="absolute inset-0 size-full overflow-visible">
            <line
                v-for="{ row } in rows"
                :key="`spoke-${row}`"
                :x1="center.x"
                :y1="center.y"
                :x2="at(row, radius).x"
                :y2="at(row, radius).y"
                class="stroke-border"
            />
            <polygon
                v-for="(ring, index) in rings"
                :key="`ring-${index}`"
                :points="ring"
                fill="none"
                class="stroke-border"
            />
            <polygon
                v-for="(shape, index) in shapes"
                :key="`shape-${index}`"
                :points="shape.path"
                :fill="shape.color"
                fill-opacity="0.2"
                :stroke="shape.color"
            />
            <AxisLabel v-for="(label, row) in labels" :key="`label-${row}`" category v-bind="label" />
            <template v-if="cursor">
                <line :x1="center.x" :y1="center.y" :x2="cursor.x" :y2="cursor.y" class="stroke-border" />
                <circle
                    v-for="(dot, index) in active"
                    :key="`dot-${index}`"
                    :cx="dot.x"
                    :cy="dot.y"
                    r="4"
                    :fill="dot.color"
                />
            </template>
        </svg>
    </HoverLayer>
</template>
