<script setup lang="ts">
import type { ActivityEntry, ActivityIndexProps, SharedProps } from '@halogenhq/core';
import EntryChanges from '@/components/entry-changes.vue';
import { DataTable } from '@/components/table/data-table';
import AppLayout from '@/layouts/app-layout.vue';
import type { PageLayout } from '@/types';

type Props = ActivityIndexProps;

// A row leads to its record's View page, or nowhere once the record is gone, and expands to the fields that its entry
// changed.
defineOptions({
    layout: ({ resource }: Props & SharedProps): PageLayout => [
        AppLayout,
        {
            title: resource.navigationLabel,
            maxContentWidth: resource.maxContentWidth,
        },
    ],
});
const { resource, records, can, recordUrls, query } = defineProps<Props>();
</script>

<template>
    <DataTable :resource="resource" :records="records" :can="can" :record-urls="recordUrls" :query="query">
        <template #expansion="{ record }"><EntryChanges :entry="record.entry as ActivityEntry" /></template>
    </DataTable>
</template>
