<script lang="ts">
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const ChartWidget = lazyPart(chunks.chart);
</script>

<script setup lang="ts">
import type { Chart, Widget } from '@halogenhq/core';
import { Deferred, usePage } from '@inertiajs/vue3';
import PartSuspense from '@/components/suspense.vue';
import { Failed, Loading } from '@/components/widgets/widget';

// The chart of a list's band, once its data and its code have come.
defineProps<{ widget: Widget; prop: string; withData: boolean }>();
const page = usePage();
</script>

<template>
    <Deferred :data="prop">
        <PartSuspense>
            <ChartWidget
                :data="page.props[prop] as Chart"
                :heading="widget.heading"
                size="band"
                :with-data="withData"
            />
            <template #fallback><Loading :widget="widget" chart-size="band" /></template>
        </PartSuspense>
        <template #fallback><Loading :widget="widget" chart-size="band" /></template>
        <template #rescue><Failed :prop="prop" /></template>
    </Deferred>
</template>
