<script lang="ts">
import { builtinName, type Resource } from '@halogenhq/core';
import { actionsOf } from '@halogenhq/core/action-run';
import { lazyPart } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

// A simple resource's create and edit modal.
const RecordModal = lazyPart(chunks.recordModal);

// The props that a lazily loaded table's page receives after it paints.
const TABLE_PROPS = ['records', 'can', 'query'];

// The modal takes the slide-over and the width of the resource's Create or Edit action.
function modalAction(resource: Resource, name: 'create' | 'edit') {
    const items = name === 'edit' ? resource.table.recordActions : resource.table.headerActions;
    return actionsOf(items).find((action) => builtinName(action) === name);
}
</script>

<script setup lang="ts">
import {
    breadcrumbItems,
    recordKey,
    type ResourceRecord,
    type ResourcesIndexProps,
    type WithOnceProps,
    widgetProp,
} from '@halogenhq/core';
import { withHeading } from '@halogenhq/core/heading';
import { RECORD_MODAL_VISIT, recordModalUrl } from '@halogenhq/core/record-modal';
import { countsBandChart, emptyStateCreates, LIST_PROPS } from '@halogenhq/core/table';
import { Deferred, usePage } from '@inertiajs/vue3';
import { computed, h, provide, shallowRef } from 'vue';
import ListActions from '@/components/list-actions.vue';
import RecordsTable from '@/components/records-table.vue';
import { RenderHook } from '@/components/render-hook';
import SubNavigation from '@/components/sub-navigation.vue';
import PartSuspense from '@/components/suspense.vue';
import DataTableLoading from '@/components/table/data-table-loading.vue';
import { COUNTS_PLACE } from '@/components/table/late-props';
import ListBand from '@/components/widgets/list-band.vue';
import { Widgets } from '@/components/widgets/widget';
import AppLayout from '@/layouts/app-layout.vue';
import { useRecordModalStart } from '@/lib/use-record-modal-start';
import type { PageLayout } from '@/types';

type Props = WithOnceProps<ResourcesIndexProps, 'resource'>;

// A simple resource's modal opens from its URL, as `?edit=12`, whose prop the list's links reload alone.
defineOptions({
    layout: ({
        resource,
        records,
        query,
        headerActions,
        actionStates,
        canCreate,
        simple,
        heading,
    }: Props): PageLayout => {
        // A nested resource's list is a page of its parent record, under the parent's list and record, a resource of a
        // cluster's under the cluster, and a lens under the resource's list.
        const parents = breadcrumbItems(resource.breadcrumbs);
        return [
            AppLayout,
            withHeading(
                {
                    title: resource.navigationLabel,
                    maxContentWidth: resource.maxContentWidth,
                    isWide: true,
                    docksActions: true,
                    breadcrumbs: parents.length ? [...parents, { title: resource.navigationLabel }] : undefined,
                    actions: h(ListActions, {
                        resource,
                        headerActions,
                        actionStates,
                        canCreate: canCreate && !emptyStateCreates(resource, records, query),
                        simple,
                    }),
                },
                heading,
            ),
        ];
    },
});
const { resource: schema, filters, headerWidgets, footerWidgets, simple, recordModal, ...list } = defineProps<Props>();
const page = usePage();
useRecordModalStart(() => (simple ? schema.form : undefined));
// The widgets read the table's query, so each visit that changes it reloads their data with the records.
const widgetProps = computed(() => [...headerWidgets, ...footerWidgets].map((widget) => widgetProp(widget.name)));
const resource = computed(() => (filters ? { ...schema, table: { ...schema.table, filters } } : schema));
const editInModal = computed(() =>
    simple
        ? {
              url: (record: ResourceRecord) => recordModalUrl(page.url, recordKey(schema, record)),
              only: RECORD_MODAL_VISIT.only,
          }
        : undefined,
);
const band = computed(() => countsBandChart(schema.table, headerWidgets));
const above = computed(() => headerWidgets.filter((widget) => widget !== band.value));
// The band gives its element, where the table puts its tabs' counts.
provide(COUNTS_PLACE, shallowRef<HTMLElement | null>(null));

const List = () => {
    const { records, can, query } = list;
    if (!records || !can || !query) return null;
    return h(RecordsTable, {
        resource: resource.value,
        records,
        can,
        recordUrls: list.recordUrls ?? undefined,
        recordActions: list.recordActions ?? undefined,
        bulkActions: list.bulkActions ?? undefined,
        recordVersions: list.recordVersions ?? undefined,
        toolbarStates: list.actionStates,
        headerActions: list.headerActions,
        query,
        groups: list.groups,
        boardColumns: list.boardColumns,
        plannerRows: list.plannerRows,
        recordParents: list.recordParents,
        pageSummaries: list.pageSummaries,
        allSummaries: list.allSummaries,
        filterForms: list.filterForms,
        filterIndicators: list.filterIndicators,
        tabCounts: list.tabCounts,
        searchCapped: list.searchCapped,
        canCreate: list.canCreate,
        savedViews: list.savedViews,
        url: page.url,
        queryProps: widgetProps.value,
        lazyStates: list.lazyStates,
        editInModal: editInModal.value,
    });
};
</script>

<template>
    <SubNavigation :items="list.subNavigation">
        <div class="flex flex-col gap-3 sm:gap-5">
            <RenderHook hook="pageHeaderWidgetsBefore" />
            <Widgets :widgets="above" above-list />
            <!-- Loaded with the page, so that the table under it keeps its place: only its chart arrives later. -->
            <ListBand v-if="band" :widget="band" />
            <RenderHook hook="pageHeaderWidgetsAfter" />
            <RenderHook hook="listRecordsTableBefore" />
            <Deferred v-if="schema.table.lazyLoaded" :data="TABLE_PROPS">
                <List />
                <template #fallback><DataTableLoading :resource="resource" /></template>
            </Deferred>
            <List v-else />
            <RenderHook hook="listRecordsTableAfter" />
            <RenderHook hook="pageFooterWidgetsBefore" />
            <Widgets :widgets="footerWidgets" />
            <RenderHook hook="pageFooterWidgetsAfter" />
        </div>
        <PartSuspense v-if="simple && recordModal">
            <RecordModal
                :resource="schema"
                :modal="recordModal"
                :action="modalAction(schema, recordModal.record ? 'edit' : 'create')"
                :only="[...LIST_PROPS, ...widgetProps]"
            />
        </PartSuspense>
    </SubNavigation>
</template>
