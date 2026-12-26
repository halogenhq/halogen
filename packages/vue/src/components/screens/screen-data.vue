<script lang="ts">
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const ChartWidget = lazyPart(chunks.chart);
const ScreenTable = lazyPart(chunks.screenTable);
const RecordView = lazyPart(() => import('@/components/record-view.vue'));
</script>

<script setup lang="ts">
import type { ScreenPartData, ScreenPartView } from '@halogenhq/core';
import type { ListParams } from '@halogenhq/core/table';
import HostComponent from '@/components/host-component.vue';
import PartSuspense from '@/components/suspense.vue';
import { StatsOverviewWidget } from '@/components/widgets/stats-overview';

const { part, data, index, loading, place, withData } = defineProps<{
    part: ScreenPartView;
    data: ScreenPartData;
    index: number;
    loading: boolean;
    place: 'page' | 'answer';
    withData: boolean;
}>();
const emit = defineEmits<{ visit: [params: ListParams] }>();
defineSlots<{ fallback?: () => unknown }>();

const visit = (params: ListParams) => emit('visit', params);
const widgetOf = () => ({ name: `part-${index}`, component: part.component ?? '', heading: part.heading });
</script>

<template>
    <StatsOverviewWidget
        v-if="data.type === 'stats'"
        :data="data.stats"
        :heading="part.heading"
        :heading-as="place === 'page' ? 'h2' : 'h5'"
    />
    <HostComponent
        v-else-if="data.type === 'widget'"
        :name="part.component ?? ''"
        :props="{ widget: widgetOf(), props: data.data }"
    >
        <template #fallback><slot name="fallback" /></template>
    </HostComponent>
    <PartSuspense v-else>
        <ChartWidget
            v-if="data.type === 'chart'"
            :data="data.chart"
            :heading="part.heading"
            :with-data="withData"
            colors-groups
        />
        <ScreenTable
            v-else-if="data.type === 'table'"
            :data="data.table"
            :heading="part.heading"
            :list-url="part.listUrl"
            :namespace="`part-${index}`"
            :source="{ visit, loading }"
            :in-answer="place === 'answer'"
        />
        <RecordView v-else-if="data.type === 'record'" v-bind="data.record" :fills-page="false" />
        <template #fallback><slot name="fallback" /></template>
    </PartSuspense>
</template>
