<script setup lang="ts">
import type { Widget } from '@halogenhq/core';
import type { ChartSize } from '@halogenhq/core/chart';
import { Deferred, usePage } from '@inertiajs/vue3';
import Failed from './failed.vue';
import Loading from './loading.vue';
import WidgetContent from './widget-content.vue';
import { SectionBody, SectionCard } from '@/components/patterns/section';

defineProps<{
    widget: Widget;
    prop: string;
    chartSize: ChartSize;
    withData: boolean;
    framed?: boolean;
}>();
const page = usePage();
</script>

<template>
    <Deferred :data="prop">
        <WidgetContent
            :widget="widget"
            :prop="prop"
            :data="page.props[prop]"
            :chart-size="chartSize"
            :with-data="withData"
        />
        <template #fallback><Loading :widget="widget" :chart-size="chartSize" /></template>
        <template #rescue>
            <Failed v-if="framed" :prop="prop" />
            <SectionCard v-else>
                <SectionBody><Failed :prop="prop" :heading="widget.heading" /></SectionBody>
            </SectionCard>
        </template>
    </Deferred>
</template>
