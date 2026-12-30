<script lang="ts">
import { lazyPart } from '@/lib/lazy';

const ChartTools = lazyPart(() => import('@/components/widgets/chart/chart-tools.vue'));
</script>

<script setup lang="ts">
import { recordTitle, trim, type ScreenPartView } from '@halogenhq/core';
import type { ListParams } from '@halogenhq/core/table';
import { computed, h, ref, shallowRef, type FunctionalComponent, type VNode } from 'vue';
import { Button } from '@/components/patterns/button';
import PartSuspense from '@/components/suspense.vue';
import { Alert, AlertAction, AlertDescription } from '@/components/ui/alert';
import { Skeleton } from '@/components/ui/skeleton';
import { StatsCard, StatsLoading, WidgetFrame } from '@/components/widgets/widget-frame';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import ScreenData from './screen-data.vue';
import { usePartData } from './use-part-data';

const { part, index, place } = defineProps<{ part: ScreenPartView; index: number; place: 'page' | 'answer' }>();

const t = useTranslator();
const headingAs = computed(() => (place === 'page' ? 'h2' : 'h5'));
const params = shallowRef<ListParams>();
const withData = ref(false);
const { state, retry } = usePartData(
    () => part,
    () => params.value,
);
const chart = computed(() => (state.value.data?.type === 'chart' ? state.value.data.chart : undefined));
// A record's title stands where the program gives the part no heading, and under the one that it gives.
const title = computed(() => {
    const { data } = state.value;
    return data?.type === 'record' ? recordTitle(data.record.resource, data.record.record) : undefined;
});
const heading = computed(() => part.heading || title.value);

const Placeholder: FunctionalComponent = () =>
    h(
        'div',
        {
            role: 'status',
            'aria-label': trim(t('widgets.loading', { heading: part.heading ?? '' })),
            class: 'flex flex-col gap-2',
        },
        [h(Skeleton, { class: 'h-6 w-1/3' }), h(Skeleton, { class: 'h-48' })],
    );
// A page's table draws its own card once it shows.
const awaitsCard = computed(() => part.type === 'table' && place === 'page');
const framed = (content: () => VNode) =>
    h(WidgetFrame, { heading: part.heading, headingAs: headingAs.value }, { default: content });
// The part's data, or what stands in its place while it loads and once it failed.
const Body: FunctionalComponent = () => {
    const { data, loading, failed } = state.value;
    if (data) {
        return h(
            ScreenData,
            {
                part,
                data,
                index,
                loading,
                place,
                withData: withData.value,
                onVisit: (next: ListParams) => (params.value = next),
            },
            { fallback: () => (awaitsCard.value ? framed(() => h(Placeholder)) : h(Placeholder)) },
        );
    }
    if (!failed) return h(Placeholder);
    return h(Alert, null, () => [
        h(AlertDescription, null, () => t('widgets.failed')),
        h(AlertAction, null, () =>
            h(Button, { variant: 'outline', size: 'xs', onClick: retry }, () => t('widgets.retry')),
        ),
    ]);
};
</script>

<template>
    <!-- A table is framed as a table, under its own heading, and figures share a card, whose header has theirs. -->
    <section
        v-if="part.type === 'table'"
        :aria-label="part.heading"
        :class="cn(place === 'answer' && !state.data && 'px-4 py-3')"
    >
        <WidgetFrame v-if="awaitsCard && !state.data" :heading="part.heading" :heading-as="headingAs">
            <Body />
        </WidgetFrame>
        <Body v-else />
    </section>
    <section v-else-if="part.type === 'stats'" :aria-label="part.heading">
        <Body v-if="state.data" />
        <StatsCard v-else-if="state.failed" :heading="part.heading" :heading-as="headingAs">
            <div class="p-4"><Body /></div>
        </StatsCard>
        <StatsLoading v-else :heading="part.heading" :heading-as="headingAs" />
    </section>
    <section v-else :aria-label="heading" class="h-full">
        <WidgetFrame :heading="heading" :heading-as="headingAs" :description="title !== heading ? title : undefined">
            <template v-if="chart" #tools>
                <PartSuspense>
                    <ChartTools v-model:with-data="withData" :data="chart" :heading="part.heading" colors-groups />
                </PartSuspense>
            </template>
            <Body />
        </WidgetFrame>
    </section>
</template>
