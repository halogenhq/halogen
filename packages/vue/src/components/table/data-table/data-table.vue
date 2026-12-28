<script lang="ts">
import { lazyPart } from '@/lib/lazy';

// A client-side table, with the features that sort and search its records in the browser.
const ClientDataTable = lazyPart(() => import('@/components/table/client-data-table.vue'));
</script>

<script setup lang="ts">
import { provide } from 'vue';
import PartSuspense from '@/components/suspense.vue';
import DataTableLoading from '@/components/table/data-table-loading.vue';
import type { DataTableProps, DataTableSlots } from '@/components/table/data-table-props';
import { SUMMARIES, TAB_COUNTS } from '@/components/table/late-props';
import ListTable from './list-table.vue';

// The counts of the tabs and the summaries of every record come after the rows, and draw the tabs and the footer alone.
const { tabCounts, summaries, ...list } = defineProps<DataTableProps>();
defineSlots<DataTableSlots>();
provide(TAB_COUNTS, () => tabCounts);
provide(SUMMARIES, () => summaries);
</script>

<template>
    <!-- TanStack takes a table's features as it creates it, so a client-side table waits for its features' chunk and is
         built once, with them. -->
    <PartSuspense v-if="list.resource.table.clientSide && !list.embedded">
        <ClientDataTable v-bind="list">
            <template v-if="$slots.actions" #actions><slot name="actions" /></template>
            <template v-if="$slots.header" #header><slot name="header" /></template>
            <template v-if="$slots.headingEnd" #headingEnd><slot name="headingEnd" /></template>
            <template v-if="$slots.expansion" #expansion="scope"><slot name="expansion" v-bind="scope" /></template>
        </ClientDataTable>
        <template #fallback><DataTableLoading :resource="list.resource" /></template>
    </PartSuspense>
    <ListTable v-else v-bind="list">
        <template v-if="$slots.actions" #actions><slot name="actions" /></template>
        <template v-if="$slots.header" #header><slot name="header" /></template>
        <template v-if="$slots.headingEnd" #headingEnd><slot name="headingEnd" /></template>
        <template v-if="$slots.expansion" #expansion="scope"><slot name="expansion" v-bind="scope" /></template>
    </ListTable>
</template>
