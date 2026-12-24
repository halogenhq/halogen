<script lang="ts">
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

// It measures its card, so the server's page holds its place and its table.
const ChartDrawing = lazyPart(chunks.chartDrawing);
</script>

<script setup lang="ts">
import type { Chart } from '@halogenhq/core';
import { chartHeight, chartMarks, isPartialBucket, saysTotals, type ChartSize } from '@halogenhq/core/chart';
import { computed } from 'vue';
import { useFormats } from './use-formats';
import BrowserSuspense from '@/components/browser-suspense.vue';
import { Skeleton } from '@/components/ui/skeleton';
import { useTranslator } from '@/lib/i18n';

const { data, colorsGroups } = defineProps<{
    data: Chart;
    heading?: string | null;
    size: ChartSize;
    colorsGroups: boolean;
}>();

const t = useTranslator();
const format = useFormats(() => data);
const drawn = computed(() => chartMarks(data, colorsGroups));
const partial = (row: number) => isPartialBucket(data, row);
</script>

<template>
    <div :style="{ blockSize: `${chartHeight(data, size)}px` }">
        <BrowserSuspense>
            <ChartDrawing
                :data="data"
                :name="heading || t('widgets.chart.unnamed')"
                :groups="drawn.groups"
                :marks="drawn.marks"
                :format="format"
                :partial="partial"
                :with-totals="size === 'band' && saysTotals(data)"
            />
            <template #fallback><Skeleton class="size-full" /></template>
        </BrowserSuspense>
    </div>
</template>
