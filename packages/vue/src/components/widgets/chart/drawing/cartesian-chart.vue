<script setup lang="ts">
import { TICK_GAP, barAt, cartesianLayout, totalOf, type Point } from '@halogenhq/core/chart-layout';
import { cartesianShape, isListed, markUrl } from '@halogenhq/core/chart-shape';
import { computed, shallowRef } from 'vue';
import AreaMarks from './area-marks.vue';
import AxisLabel from './axis-label.vue';
import BarMarks from './bar-marks.vue';
import type { Hover, Tip } from './hover';
import HoverLayer from './hover-layer.vue';
import LineMarks from './line-marks.vue';
import type { SizedProps } from './props';
import { useDirection, useTranslator } from '@/lib/i18n';

// Lines, areas and bars over the chart's labels. The value axis sits at the inline start, so a right-to-left page draws
// its first label on the right. The line that leads to the bucket still in progress is dashed, to a hollow dot, over no
// fill.
const { data, groups, marks, partial, format, size, measure, withTotals = false } = defineProps<SizedProps>();

const t = useTranslator();
const direction = useDirection();
const rtl = computed(() => direction.value === 'rtl');
const isBars = computed(() => data.type === 'bar');
const shape = computed(() => cartesianShape(data, { groups, marks, partial, withTotals }));
const layout = computed(() =>
    cartesianLayout({
        chart: data,
        shape: shape.value,
        size,
        rtl: rtl.value,
        measure,
        format,
        withTotals,
    }),
);
const plotEnd = computed(() => ({
    x: layout.value.plot.left + layout.value.plot.width,
    y: layout.value.plot.top + layout.value.plot.height,
}));
// Beside the plot, at the inline start.
const axis = computed(() =>
    rtl.value
        ? ({ x: plotEnd.value.x + TICK_GAP, anchor: 'start' } as const)
        : ({ x: layout.value.plot.left - TICK_GAP, anchor: 'end' } as const),
);
const beside = computed(() => (shape.value.horizontal ? layout.value.categories : layout.value.values));
const under = computed(() => (shape.value.horizontal ? layout.value.values : layout.value.categories));

const last = computed(() => data.labels.length - 1);
const dots = computed(() =>
    isBars.value
        ? []
        : layout.value.series.flatMap(({ index, isProgress, spans }) => {
              const end = spans[last.value];
              if (!end || !(isProgress || shape.value.rows.length === 1)) return [];
              const place = { cx: layout.value.categoryAt(last.value), cy: layout.value.valueAt(end.to) };
              const hollow = { r: 4, fill: 'var(--card)', 'stroke-width': 2 };
              return [
                  {
                      ...place,
                      ...(isProgress ? hollow : { r: 3, fill: marks[index] }),
                      stroke: marks[index],
                  },
              ];
          }),
);

const hover = shallowRef<Hover>();
function hoverOf(row: number, point?: Point): Hover {
    const { plot, categoryAt } = layout.value;
    const at = categoryAt(row);
    return shape.value.horizontal
        ? { row, x: point?.x ?? plot.left + plot.width / 2, y: at }
        : { row, x: at, y: point?.y ?? plot.top + plot.height / 2 };
}
function locate(point: Point): Hover | undefined {
    const row = layout.value.rowAt(point);
    if (row === undefined) return undefined;
    const bar = isBars.value ? barAt(layout.value, shape.value, withTotals, point) : undefined;
    return { ...hoverOf(row, point), url: bar && markUrl(data, bar.index, row) };
}

const active = computed(() => {
    const row = hover.value?.row;
    if (row === undefined || isBars.value) return [];
    return layout.value.series.flatMap(({ index, spans }) => {
        const span = spans[row];
        return span ? [{ x: layout.value.categoryAt(row), y: layout.value.valueAt(span.to), color: marks[index] }] : [];
    });
});
const tip = computed<Tip | undefined>(() => {
    const row = hover.value?.row;
    if (row === undefined || !shape.value.rows[row]) return undefined;
    const label = format.longLabel(data.labels[row]);
    const values = shape.value.rows[row];
    return {
        title: partial(row) ? t('widgets.chart.partial', { label }) : label,
        entries: layout.value.series
            .filter(({ key }) => values[key] != null && isListed(data, key, row))
            .map(({ key, index }) => ({
                key,
                label: data.datasets[index].label,
                value: format.value(values[key]),
                color: values.fill ?? marks[index],
            })),
    };
});
</script>

<template>
    <HoverLayer
        v-model:hover="hover"
        :name="name"
        :plot="layout.plot"
        :tip="tip"
        :locate="locate"
        :rows="data.labels.length"
        :rtl="rtl"
        :hover-of="hoverOf"
    >
        <svg direction="ltr" aria-hidden="true" class="absolute inset-0 size-full overflow-visible">
            <template v-if="!withTotals">
                <line
                    v-for="line in layout.lines"
                    :key="line"
                    v-bind="
                        shape.horizontal
                            ? { x1: line, x2: line, y1: layout.plot.top, y2: plotEnd.y }
                            : { x1: layout.plot.left, x2: plotEnd.x, y1: line, y2: line }
                    "
                    class="stroke-border/50"
                />
                <AxisLabel
                    v-for="tick in beside"
                    :key="tick.value"
                    :category="shape.horizontal"
                    :x="axis.x"
                    :y="tick.at"
                    :text="tick.text"
                    :anchor="axis.anchor"
                />
            </template>
            <line v-else :x1="layout.plot.left" :x2="plotEnd.x" :y1="plotEnd.y" :y2="plotEnd.y" class="stroke-border" />
            <AxisLabel
                v-for="tick in under"
                :key="tick.value"
                :category="!shape.horizontal"
                :x="tick.at"
                :y="plotEnd.y + TICK_GAP"
                :text="tick.text"
                anchor="middle"
                side="under"
            />
            <rect
                v-if="hover && isBars && !withTotals"
                v-bind="
                    shape.horizontal
                        ? {
                              x: layout.plot.left,
                              y: hover.y - layout.band / 2,
                              width: layout.plot.width,
                              height: layout.band,
                          }
                        : {
                              x: hover.x - layout.band / 2,
                              y: layout.plot.top,
                              width: layout.band,
                              height: layout.plot.height,
                          }
                "
                class="fill-muted"
            />
        </svg>
        <BarMarks
            v-if="isBars"
            :shape="shape"
            :layout="layout"
            :size="size"
            :rtl="rtl"
            :marks="marks"
            :with-totals="withTotals"
        />
        <AreaMarks
            v-else-if="data.type === 'area'"
            :curve="data.curve ?? 'linear'"
            :layout="layout"
            :size="size"
            :rtl="rtl"
            :marks="marks"
        />
        <LineMarks
            v-else
            :curve="data.curve ?? 'linear'"
            :rows="shape.rows"
            :layout="layout"
            :size="size"
            :rtl="rtl"
            :marks="marks"
        />
        <svg direction="ltr" aria-hidden="true" class="pointer-events-none absolute inset-0 size-full overflow-visible">
            <circle v-for="(dot, index) in dots" :key="index" v-bind="dot" />
            <line
                v-if="hover && (!isBars || withTotals)"
                :x1="hover.x"
                :x2="hover.x"
                :y1="layout.plot.top"
                :y2="plotEnd.y"
                class="stroke-border"
            />
            <circle
                v-for="(dot, index) in active"
                :key="`active-${index}`"
                :cx="dot.x"
                :cy="dot.y"
                r="4"
                :fill="dot.color"
            />
            <template v-if="withTotals">
                <text
                    v-for="row in shape.rows"
                    :key="row.row"
                    :x="layout.categoryAt(row.row)"
                    :y="layout.valueAt(totalOf(row)) - 6"
                    text-anchor="middle"
                    class="fill-foreground text-xs font-medium"
                    v-text="format.value(totalOf(row))"
                />
            </template>
        </svg>
    </HoverLayer>
</template>
