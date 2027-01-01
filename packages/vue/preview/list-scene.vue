<script setup lang="ts">
import { listProps, type ListScene } from '@halogenhq/conformance/scene';
import { withLazyStates } from '@halogenhq/core/table';
import { computed } from 'vue';
import RelationManagerTable from '@/components/relation-managers/relation-manager-table.vue';
import { DataTable } from '@/components/table/data-table';

// A relation manager's table when the scene has header actions.
const { scene } = defineProps<{ scene: ListScene }>();
const list = computed(() => listProps(scene));
const table = computed(() => {
    const { resource, props } = scene;
    const { can, recordActions, bulkActions, toolbarStates, query, paginator } = list.value;
    return {
        resource,
        records: withLazyStates(paginator, props?.lazyStates, resource.recordRouteKeyName),
        can,
        recordActions,
        bulkActions,
        toolbarStates,
        query,
        groups: props?.groups,
        boardColumns: props?.boardColumns,
        plannerRows: props?.plannerRows,
        recordParents: props?.recordParents,
        filterIndicators: props?.filterIndicators,
        summaries: props?.allSummaries && { page: props.pageSummaries, all: props.allSummaries },
        tabCounts: props?.tabCounts,
        searchCapped: props?.searchCapped,
        savedViews: props?.savedViews,
        url: '/admin/posts',
    };
});
</script>

<template>
    <RelationManagerTable
        v-if="scene.resource.table.headerActions.length > 0"
        name="posts"
        :owner="{ ...scene.resource, slug: 'staff' }"
        :record="{ id: 1, name: 'Ada Lovelace' }"
    />
    <DataTable v-else v-bind="table" />
</template>
