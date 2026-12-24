<script lang="ts">
// Between the pointer and the tooltip.
const OFFSET = 10;

// After `at`, or before it where the tooltip would cross the plot's end.
function placed(at: number, size: number, start: number, length: number) {
    const after = at + OFFSET;
    return Math.max(after + size > start + length ? at - size - OFFSET : after, start);
}
</script>

<script setup lang="ts">
import type { Plot, Point } from '@halogenhq/core/chart-layout';
import { computed, shallowRef, useTemplateRef, watchPostEffect } from 'vue';
import type { Tip } from './hover';
import { ChartTooltipContent } from '@/components/ui/chart';

// The registry's tooltip, with the values written in the chart's format.
const { tip, at, plot } = defineProps<{ tip: Tip; at: Point; plot: Plot }>();

const box = useTemplateRef<HTMLElement>('box');
const place = shallowRef<Point>();
const config = computed(() => Object.fromEntries(tip.entries.map(({ key, label, color }) => [key, { label, color }])));
const values = computed(() => Object.fromEntries(tip.entries.map(({ key, value }) => [key, value])));

watchPostEffect(() => {
    // Its width follows what it shows.
    void tip;
    if (!box.value) return;
    const { offsetWidth, offsetHeight } = box.value;
    place.value = {
        x: placed(at.x, offsetWidth, plot.left, plot.width),
        y: placed(at.y, offsetHeight, plot.top, plot.height),
    };
});
</script>

<template>
    <div
        ref="box"
        data-slot="chart-tooltip"
        class="pointer-events-none absolute z-1"
        :style="{
            left: 0,
            top: 0,
            transform: place && `translate(${place.x}px, ${place.y}px)`,
            visibility: place ? 'visible' : 'hidden',
        }"
    >
        <ChartTooltipContent
            :payload="values"
            :config="config"
            :x="0"
            :hide-label="tip.title === undefined"
            :label-formatter="() => tip.title ?? ''"
        />
    </div>
</template>
