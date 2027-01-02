<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const ChartControls = lazyPart(() => import('@/components/widgets/chart/chart-controls.vue'));
const ChartTools = lazyPart(() => import('@/components/widgets/chart/chart-tools.vue'));
</script>

<script setup lang="ts">
import { widgetError, widgetProp, type Chart, type Widget } from '@halogenhq/core';
import { usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import PartSuspense from '@/components/suspense.vue';

// The chart's legend and controls come with its data.
const { widget } = defineProps<{ widget: Widget }>();
const open = defineModel<boolean>('open', { required: true });
const withData = defineModel<boolean>('withData', { required: true });

const page = usePage();
const prop = computed(() => widgetProp(widget.name));
const data = computed(() => {
    const held = page.props[prop.value];
    return widgetError(held) === undefined ? (held as Chart | undefined) : undefined;
});
</script>

<template>
    <PartSuspense v-if="data">
        <ChartTools v-model:with-data="withData" :data="data" :heading="widget.heading" :shown="open">
            <template #controls>
                <ChartControls
                    v-model:open="open"
                    :data="data"
                    :name="widget.name"
                    :prop="prop"
                    :heading="widget.heading"
                />
            </template>
        </ChartTools>
    </PartSuspense>
</template>
