<script setup lang="ts">
import type { Plot, Point } from '@halogenhq/core/chart-layout';
import { markClicks } from '@halogenhq/core/chart-shape';
import { ref } from 'vue';
import ChartTip from './chart-tip.vue';
import type { Hover, Tip } from './hover';

// The drawing with its tooltip. The arrow keys step through a chart's categories, `rows` of them. A chart without them
// is a picture, whose values the table lists.
const { rows, rtl, locate, hoverOf } = defineProps<{
    name: string;
    // The tooltip stays within it.
    plot: Plot;
    tip: Tip | undefined;
    // What lies under the pointer.
    locate: (point: Point) => Hover | undefined;
    rows?: number;
    rtl?: boolean;
    hoverOf?: (row: number) => Hover;
}>();
const hover = defineModel<Hover>('hover');

// The category that the keyboard was last on.
const stepped = ref(0);

function under(event: { clientX: number; clientY: number }, element: EventTarget | null) {
    const { left, top } = (element as HTMLElement).getBoundingClientRect();
    return locate({ x: event.clientX - left, y: event.clientY - top });
}

const clicks = markClicks();
function open(event: MouseEvent) {
    const mark = under(event, event.currentTarget);
    if (mark?.url) clicks.open(mark.url, mark.row, event);
}

function step(to: number) {
    if (!rows || !hoverOf) return;
    stepped.value = Math.min(Math.max(to, 0), rows - 1);
    hover.value = hoverOf(stepped.value);
}

function press({ key }: KeyboardEvent) {
    const row = hover.value?.row ?? stepped.value;
    const forward = rtl ? 'ArrowLeft' : 'ArrowRight';
    if (key === 'ArrowLeft' || key === 'ArrowRight') step(row + (key === forward ? 1 : -1));
    else if (key === 'Enter' && hover.value) hover.value = undefined;
    else if (key === 'Enter') step(row);
}
</script>

<template>
    <div
        :role="rows === undefined ? 'img' : 'application'"
        :aria-label="name"
        :tabindex="rows === undefined ? undefined : 0"
        :class="['absolute inset-0 outline-none', hover?.url && 'cursor-pointer']"
        @pointerdown="clicks.press($event.pointerType)"
        @click="open"
        @mousemove="hover = under($event, $event.currentTarget)"
        @mouseleave="hover = undefined"
        @touchmove.passive="hover = under($event.touches[0], $event.currentTarget)"
        @focus="!hover && step(0)"
        @blur="hover = undefined"
        @keydown="press"
    >
        <slot />
        <ChartTip v-if="hover && tip && tip.entries.length > 0" :tip="tip" :at="hover" :plot="plot" />
    </div>
</template>
