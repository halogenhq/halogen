<script setup lang="ts">
import type { Chart } from '@halogenhq/core';
import { computed } from 'vue';
import { useFormats } from './use-formats';
import ValueLink from './value-link.vue';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { useTranslator } from '@/lib/i18n';

const { data } = defineProps<{ data: Chart; caption?: string | null }>();

const t = useTranslator();
const format = useFormats(() => data);
const bubble = computed(() => data.type === 'bubble');
const points = computed(() =>
    data.datasets.flatMap(({ label, points, urls }) =>
        (points ?? []).map((point, index) => ({ label, url: urls?.[index], ...point })),
    ),
);
</script>

<template>
    <Table>
        <caption v-if="caption" class="sr-only">
            {{ caption }}
        </caption>
        <TableHeader>
            <TableRow>
                <TableHead scope="col">{{ t('widgets.chart.dataset') }}</TableHead>
                <TableHead scope="col" class="text-end">{{ t('widgets.chart.x') }}</TableHead>
                <TableHead scope="col" class="text-end">{{ t('widgets.chart.y') }}</TableHead>
                <TableHead v-if="bubble" scope="col" class="text-end">{{ t('widgets.chart.size') }}</TableHead>
            </TableRow>
        </TableHeader>
        <TableBody>
            <TableRow v-for="(point, index) in points" :key="index">
                <TableHead scope="row" class="font-normal">{{ point.label }}</TableHead>
                <TableCell class="text-end tabular-nums">{{ format.number(point.x) }}</TableCell>
                <TableCell class="text-end tabular-nums">
                    <ValueLink :url="point.url">{{ format.value(point.y) }}</ValueLink>
                </TableCell>
                <TableCell v-if="bubble" class="text-end tabular-nums">{{ format.number(point.r) }}</TableCell>
            </TableRow>
        </TableBody>
    </Table>
</template>
