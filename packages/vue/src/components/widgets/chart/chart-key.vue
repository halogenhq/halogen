<script setup lang="ts">
import type { Chart } from '@halogenhq/core';
import { chartMarks, isSliced } from '@halogenhq/core/chart';
import { computed } from 'vue';
import { useFormats } from './use-formats';
import { useTranslator } from '@/lib/i18n';

// The legend of a chart with several series, or of a pie's slices, in the order of their declaration.
const { data, colorsGroups = false } = defineProps<{
    data: Chart;
    heading?: string | null;
    colorsGroups?: boolean;
}>();

const t = useTranslator();
const format = useFormats(() => data);
const names = computed(() =>
    isSliced(data) ? data.labels.map(format.value.longLabel) : data.datasets.map(({ label }) => label),
);
const marks = computed(() => chartMarks(data, colorsGroups).marks);
</script>

<template>
    <ul
        v-if="names.length > 1 || isSliced(data)"
        :aria-label="t('widgets.chart.legend', { heading: heading || t('widgets.chart.unnamed') })"
        class="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-muted-foreground"
    >
        <li v-for="(name, index) in names" :key="index" class="flex items-center gap-1.5">
            <span aria-hidden="true" class="size-2 rounded-[2px]" :style="{ background: marks[index] }" />
            {{ name }}
        </li>
    </ul>
</template>
