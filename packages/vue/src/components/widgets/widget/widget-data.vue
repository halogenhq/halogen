<script setup lang="ts">
import { widgetError, type Widget } from '@halogenhq/core';
import type { ChartSize } from '@halogenhq/core/chart';
import { Deferred, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import Loading from './loading.vue';
import WidgetContent from './widget-content.vue';
import WidgetFailed from './widget-failed.vue';

const { prop } = defineProps<{
    widget: Widget;
    prop: string;
    chartSize: ChartSize;
    withData: boolean;
    framed?: boolean;
}>();
const page = usePage();
const error = computed(() => widgetError(page.props[prop]));
</script>

<template>
    <Deferred :data="prop">
        <WidgetFailed v-if="error !== undefined" :widget="widget" :prop="prop" :framed="framed" :error="error" />
        <WidgetContent
            v-else
            :widget="widget"
            :prop="prop"
            :data="page.props[prop]"
            :chart-size="chartSize"
            :with-data="withData"
        />
        <template #fallback><Loading :widget="widget" :chart-size="chartSize" /></template>
        <template #rescue>
            <WidgetFailed :widget="widget" :prop="prop" :framed="framed" />
        </template>
    </Deferred>
</template>
