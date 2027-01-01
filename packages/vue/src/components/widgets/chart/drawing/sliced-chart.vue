<script lang="ts">
// Room for a line of text around the slices, 20 px out, where their values stand.
const MARGIN = 28;
const LABEL_OFFSET = 20;
// A thinner slice's value would run into the next one's, and the table and the tooltip have it.
const THINNEST = 0.04;
</script>

<script setup lang="ts">
import { anchorBeside, onCircle, type Point } from '@halogenhq/core/chart-layout';
import { chartSlices, markUrl, type ChartSlice } from '@halogenhq/core/chart-shape';
import { VisCircularBar, VisDonut, VisSingleContainer } from '@unovis/vue';
import { computed, shallowRef } from 'vue';
import type { Hover, Tip } from './hover';
import HoverLayer from './hover-layer.vue';
import type { SizedProps } from './props';

const { data, marks, format, size } = defineProps<SizedProps>();

const slices = computed(() => chartSlices(data, marks));
const plot = computed(() => ({
    left: MARGIN,
    top: MARGIN,
    width: Math.max(0, size.width - 2 * MARGIN),
    height: Math.max(0, size.height - 2 * MARGIN),
}));
const center = computed(() => ({ x: size.width / 2, y: size.height / 2 }));
const radius = computed(() => Math.min(plot.value.width, plot.value.height) / 2);
const hole = computed(() => (data.type === 'doughnut' ? radius.value * 0.6 : 0));
const frame = computed(() => ({ ...size, duration: 0 }));

const arcs = computed(() => {
    const total = slices.value.reduce((sum, slice) => sum + slice.size, 0);
    let from = 0;
    return slices.value.map((slice) => {
        const share = total > 0 ? slice.size / total : 0;
        const start = from;
        from += share * 2 * Math.PI;
        return { slice, share, start, end: from, reach: slice.reach * radius.value };
    });
});
const values = computed(() =>
    arcs.value
        .filter(({ share }) => share >= THINNEST)
        .map(({ slice, start, end, reach }) => {
            const place = onCircle(center.value, reach + LABEL_OFFSET, (start + end) / 2);
            return {
                ...place,
                row: slice.row,
                anchor: anchorBeside(place.x, center.value.x),
                text: format.value(slice.figure),
            };
        }),
);

const hover = shallowRef<Hover>();
function locate({ x, y }: Point): Hover | undefined {
    const [dx, dy] = [x - center.value.x, y - center.value.y];
    const far = Math.hypot(dx, dy);
    const angle = (Math.atan2(dx, -dy) + 2 * Math.PI) % (2 * Math.PI);
    const arc = arcs.value.find(
        ({ start, end, reach }) => angle >= start && angle < end && far >= hole.value && far <= reach,
    );
    if (!arc) return undefined;
    const middle = onCircle(center.value, (hole.value + arc.reach) / 2, (arc.start + arc.end) / 2);
    return { ...middle, row: arc.slice.row, url: markUrl(data, 0, arc.slice.row) };
}
const tip = computed<Tip | undefined>(() => {
    const slice = hover.value && slices.value[hover.value.row];
    if (!slice) return undefined;
    const { row, figure, fill } = slice;
    const label = format.longLabel(data.labels[row]);
    return { entries: [{ key: slice.slice, label, value: format.value(figure), color: fill }] };
});
</script>

<template>
    <HoverLayer v-model:hover="hover" :name="name" :plot="plot" :tip="tip" :locate="locate">
        <VisSingleContainer
            v-if="radius > 0"
            v-bind="frame"
            :key="data.type"
            :data="slices"
            class="absolute inset-0 [--vis-circular-bar-bar-stroke-color:var(--card)] [--vis-circular-bar-bar-stroke-width:2px] [--vis-donut-segment-stroke-color:var(--card)] [--vis-donut-segment-stroke-width:2px]"
        >
            <VisCircularBar
                v-if="data.type === 'polarArea'"
                :value="(slice: ChartSlice) => slice.reach"
                :max-value="1"
                :color="(slice: ChartSlice) => slice.fill"
                :radius="radius"
                :angle-range="[0, 2 * Math.PI]"
                :inner-radius="0"
                :bar-padding="0"
                :corner-radius="0"
                :inner-corner-radius="0"
                :show-background="false"
            />
            <VisDonut
                v-else
                :value="(slice: ChartSlice) => slice.size"
                :color="(slice: ChartSlice) => slice.fill"
                :radius="radius"
                :arc-width="hole > 0 ? radius - hole : 0"
                :show-background="false"
            />
        </VisSingleContainer>
        <svg direction="ltr" aria-hidden="true" class="pointer-events-none absolute inset-0 size-full overflow-visible">
            <text
                v-for="value in values"
                :key="value.row"
                :x="value.x"
                :y="value.y"
                :text-anchor="value.anchor"
                dominant-baseline="central"
                class="fill-foreground text-xs font-medium"
                v-text="value.text"
            />
        </svg>
    </HoverLayer>
</template>
