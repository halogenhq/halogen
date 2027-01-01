<script setup lang="ts">
import type { ActivityEntry, ActivityIndexProps, ResourceRecord, SharedProps } from '@halogenhq/core';
import { EXPORT_ACTIONS, EXPORT_STATES, withEntryTitles } from '@halogenhq/core/activity';
import { computed, h } from 'vue';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import { ActivityChanges } from '@/components/activity-timeline';
import { DataTable } from '@/components/table/data-table';
import AppLayout from '@/layouts/app-layout.vue';
import type { PageLayout } from '@/types';

type Props = ActivityIndexProps;

// A row leads to its record's View page, or nowhere once the record is gone, and expands to the fields that its entry
// changed, if any.
defineOptions({
    layout: ({ resource }: Props & SharedProps): PageLayout => [
        AppLayout,
        {
            title: resource.navigationLabel,
            maxContentWidth: resource.maxContentWidth,
            docksActions: true,
            actions: resource.table.exporter
                ? h(ResourceHeaderActions, {
                      resource,
                      actions: EXPORT_ACTIONS,
                      states: EXPORT_STATES,
                      deepLinks: true,
                  })
                : undefined,
        },
    ],
});
const { resource, records, can, recordUrls, query } = defineProps<Props>();
const entries = computed(() => withEntryTitles(records));
const changesOf = (record: ResourceRecord) => (record.entry as ActivityEntry).changes;
</script>

<template>
    <DataTable
        :resource="resource"
        :records="entries"
        :can="can"
        :record-urls="recordUrls"
        :query="query"
        :can-expand="(record) => changesOf(record).length > 0"
    >
        <template #expansion="{ record }">
            <div class="px-4 py-3 group-data-[slot=item]/card:px-0 group-data-[slot=item]/card:pb-1">
                <ActivityChanges :changes="changesOf(record)" />
            </div>
        </template>
    </DataTable>
</template>
