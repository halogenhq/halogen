import type { ActivityEntry, ActivityIndexProps, ResourceRecord, SharedProps } from '@halogenhq/core';
import { EXPORT_ACTIONS, EXPORT_STATES, withEntryTitles } from '@halogenhq/core/activity';
import { useMemo } from 'react';
import { ResourceHeaderActions } from '@/components/actions/header-actions';
import { ActivityChanges } from '@/components/activity/activity-changes';
import { DataTable } from '@/components/table/data-table';
import AppLayout from '@/layouts/app-layout';
import type { PageLayout } from '@/types';

type Props = ActivityIndexProps;

// A row leads to its record's View page, or nowhere once the record is gone, and expands to the fields that its entry
// changed, if any.
export default function Index({ resource, records, can, recordUrls, query }: Props) {
    const entries = useMemo(() => withEntryTitles(records), [records]);
    return (
        <DataTable
            resource={resource}
            records={entries}
            can={can}
            recordUrls={recordUrls}
            query={query}
            renderExpansion={entryChanges}
            canExpand={hasChanges}
        />
    );
}

const hasChanges = (record: ResourceRecord) => (record.entry as ActivityEntry).changes.length > 0;

function entryChanges(record: ResourceRecord) {
    return (
        <div className="px-4 py-3 group-data-[slot=item]/card:px-0 group-data-[slot=item]/card:pb-1">
            <ActivityChanges changes={(record.entry as ActivityEntry).changes} />
        </div>
    );
}

Index.layout = ({ resource }: Props & SharedProps): PageLayout => [
    AppLayout,
    {
        title: resource.navigationLabel,
        maxContentWidth: resource.maxContentWidth,
        docksActions: true,
        actions: resource.table.exporter && (
            <ResourceHeaderActions resource={resource} actions={EXPORT_ACTIONS} states={EXPORT_STATES} deepLinks />
        ),
    },
];
