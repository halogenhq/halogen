<script module lang="ts">
    import type { ActivityIndexProps, SharedProps } from '@halogenhq/core';
    import AppLayout from '@/layouts/app-layout.svelte';
    import type { PageLayout } from '@/types';

    export const layout = ({ resource }: ActivityIndexProps & SharedProps): PageLayout => [
        AppLayout,
        {
            title: resource.navigationLabel,
            maxContentWidth: resource.maxContentWidth,
        },
    ];
</script>

<script lang="ts">
    import type { ActivityEntry, ResourceRecord } from '@halogenhq/core';
    import EntryChanges from '@/components/activity-timeline/entry-changes.svelte';
    import DataTable from '@/components/table/data-table.svelte';

    // A row leads to its record's View page, or nowhere once the record is gone, and expands to the fields that its entry
    // changed.
    let { resource, records, can, recordUrls, query }: ActivityIndexProps = $props();
</script>

<DataTable {resource} {records} {can} {recordUrls} {query}>
    {#snippet expansion(record: ResourceRecord)}<EntryChanges entry={record.entry as ActivityEntry} />{/snippet}
</DataTable>
