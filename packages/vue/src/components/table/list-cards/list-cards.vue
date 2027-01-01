<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// A list's cards, on a phone or for a columns layout, load as they first show.
const DataTableCards = lazyPart(() => import('@/components/table/data-table-cards/data-table-cards.vue'));
const DataTableGroupHeading = lazyPart(
    () => import('@/components/table/data-table-group-row/data-table-group-heading.vue'),
);
// As the table's rows of summaries do, with the first list whose columns summarize their values.
const GroupSummary = lazyPart(() => import('@/components/table/data-table-summary/group-summary.vue'));
const CardsSummary = lazyPart(() => import('@/components/table/data-table-summary/cards-summary.vue'));
const CardsFooterSummary = lazyPart(() => import('@/components/table/data-table-summary/cards-footer-summary.vue'));
</script>

<script setup lang="ts">
import type { Column, ColumnSummaries, RecordGroup, Resource } from '@halogenhq/core';
import { groupId, summarizers, type GroupedRows, type HeadingLevel } from '@halogenhq/core/table';
import { computed, inject } from 'vue';
import PartSuspense from '@/components/suspense.vue';
import { SUMMARIES } from '@/components/table/late-props';
import { useIsOnCard } from '@/components/table/list-frame';
import type { GroupProps } from '@/components/table/use-list-table';
import type { ListRow, RowStateOf } from '@/components/table/use-rows-context';
import { Bare } from '@/lib/bare';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import CardsLoading from './cards-loading.vue';

// A list's records as cards, in place of the table's rows.
const { resource, columns, isCollapsed } = defineProps<{
    resource: Resource;
    stateOf: RowStateOf;
    runs: GroupedRows<ListRow>[];
    isEmpty: boolean;
    selectable: boolean;
    loading: boolean;
    columns: Column[];
    linkColumn: string | undefined;
    isCollapsed: (group: RecordGroup | null) => boolean;
    groupProps: (group: RecordGroup) => GroupProps;
    // Under the heading that the cards stand under, the page's or the table's own.
    groupLevel: HeadingLevel;
    isBrief?: boolean;
}>();
defineSlots<{ empty?: () => unknown }>();
const t = useTranslator();
const summaries = inject(SUMMARIES, () => undefined);
const isOnCard = useIsOnCard();
// One record to a line needs no boxes on the list's card, which rules part.
const isLines = computed(() => isOnCard && !resource.table.contentGrid && !resource.table.columnsLayout?.length);
const loadingLabel = computed(() => t('table.loading', { label: resource.pluralModelLabel }));
const summarized = computed(() => columns.filter((column) => summarizers(column).length > 0));
const isSummed = (group: RecordGroup) =>
    summarized.value.length > 0 && !!group.summaries && Object.keys(group.summaries).length > 0;
// As in the table, a single column's summary and a collapsed group's are in the group's heading.
const isInHeading = (group: RecordGroup) => summarized.value.length === 1 || isCollapsed(group);
</script>

<template>
    <CardsLoading v-if="isEmpty && loading" :label="loadingLabel" />
    <div v-else-if="isEmpty" :class="isOnCard ? 'border-t' : 'rounded-md border'"><slot name="empty" /></div>
    <PartSuspense v-else>
        <component
            :is="isOnCard ? 'div' : Bare"
            v-bind="isOnCard ? { class: cn('flex flex-col border-t', !isLines && 'gap-4 p-4') } : {}"
        >
            <template v-for="(run, index) in runs" :key="run.group ? groupId(run.group) : `rows-${index}`">
                <DataTableGroupHeading
                    v-if="run.group"
                    :level="groupLevel"
                    :is-band="isLines"
                    v-bind="groupProps(run.group)"
                >
                    <template v-if="isSummed(run.group) && isInHeading(run.group)" #summary>
                        <PartSuspense>
                            <GroupSummary :columns="summarized" :values="run.group.summaries as ColumnSummaries" />
                        </PartSuspense>
                    </template>
                </DataTableGroupHeading>
                <DataTableCards
                    v-if="!isCollapsed(run.group)"
                    :label="
                        run.group ? groupProps(run.group).title : (resource.table.heading ?? resource.navigationLabel)
                    "
                    :cards="run.rows.map(stateOf)"
                    :columns="columns"
                    :layout="resource.table.columnsLayout"
                    :grid="resource.table.contentGrid"
                    :link-column="linkColumn"
                    :selectable="selectable"
                    :loading="loading"
                    :is-lines="isLines"
                    :is-brief="isBrief"
                />
                <PartSuspense v-if="run.group && isSummed(run.group) && !isInHeading(run.group)">
                    <CardsSummary
                        :columns="columns"
                        :heading="groupProps(run.group).title"
                        without-heading
                        :is-band="isLines"
                        :values="run.group.summaries as ColumnSummaries"
                    />
                </PartSuspense>
            </template>
        </component>
        <PartSuspense v-if="summarized.length > 0 && summaries()">
            <CardsFooterSummary :columns="columns" :label="resource.pluralModelLabel" :summaries="summaries()!" />
        </PartSuspense>
        <template #fallback><CardsLoading :label="loadingLabel" /></template>
    </PartSuspense>
</template>
