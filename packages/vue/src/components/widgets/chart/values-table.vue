<script setup lang="ts">
import type { Chart } from '@halogenhq/core';
import { isPartialBucket, isSliced } from '@halogenhq/core/chart';
import { computed } from 'vue';
import { useFormats } from './use-formats';
import ValueLink from './value-link.vue';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useTranslator } from '@/lib/i18n';

// The bucket still in progress is said so. A pie, a doughnut and a polar area show their first dataset alone.
const { data } = defineProps<{ data: Chart; caption?: string | null }>();

const t = useTranslator();
const format = useFormats(() => data);
const datasets = computed(() => (isSliced(data) ? data.datasets.slice(0, 1) : data.datasets));

function bucket(label: Chart['labels'][number], row: number) {
    const long = format.value.longLabel(label);
    return isPartialBucket(data, row) ? t('widgets.chart.partial', { label: long }) : long;
}
</script>

<template>
    <Table>
        <caption v-if="caption" class="sr-only">
            {{ caption }}
        </caption>
        <TableHeader>
            <TableRow>
                <TableHead scope="col">{{ t('widgets.chart.label') }}</TableHead>
                <TableHead v-for="(dataset, index) in datasets" :key="index" scope="col" class="text-end">
                    {{ dataset.label }}
                </TableHead>
            </TableRow>
        </TableHeader>
        <TableBody>
            <TableRow v-for="(label, row) in data.labels" :key="row">
                <TableHead scope="row" class="font-normal">{{ bucket(label, row) }}</TableHead>
                <TableCell v-for="(dataset, index) in datasets" :key="index" class="text-end tabular-nums">
                    <ValueLink :url="dataset.urls?.[row]">{{ format.value(dataset.data?.[row]) }}</ValueLink>
                </TableCell>
            </TableRow>
        </TableBody>
    </Table>
</template>
