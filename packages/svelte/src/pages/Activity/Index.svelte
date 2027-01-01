<script module lang="ts">
    import type { ActivityIndexProps, SharedProps } from '@halogenhq/core';
    import ExportLog from '@/components/activity-timeline/export-log.svelte';
    import AppLayout from '@/layouts/app-layout.svelte';
    import type { PageLayout } from '@/types';

    export const layout = ({ resource }: ActivityIndexProps & SharedProps): PageLayout => [
        AppLayout,
        {
            title: resource.navigationLabel,
            maxContentWidth: resource.maxContentWidth,
            docksActions: true,
            actions: resource.table.exporter ? actions : undefined,
        },
    ];
</script>

<script lang="ts">
    import type { ActivityEntry, ResourceRecord } from '@halogenhq/core';
    import { withEntryTitles } from '@halogenhq/core/activity';
    import ActivityChanges from '@/components/activity-timeline/activity-changes.svelte';
    import DataTable from '@/components/table/data-table.svelte';

    // A row leads to its record's View page, or nowhere once the record is gone, and expands to the fields that its entry
    // changed, if any.
    let { resource, records, can, recordUrls, query }: ActivityIndexProps = $props();
    const entries = $derived(withEntryTitles(records));
    const changesOf = (record: ResourceRecord) => (record.entry as ActivityEntry).changes;
</script>

{#snippet actions()}
    <ExportLog />
{/snippet}

<DataTable {resource} records={entries} {can} {recordUrls} {query} canExpand={(record) => changesOf(record).length > 0}>
    {#snippet expansion(record: ResourceRecord)}
        <div class="px-4 py-3 group-data-[slot=item]/card:px-0 group-data-[slot=item]/card:pb-1">
            <ActivityChanges changes={changesOf(record)} />
        </div>
    {/snippet}
</DataTable>
