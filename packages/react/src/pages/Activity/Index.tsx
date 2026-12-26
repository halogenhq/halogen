import type { ActivityEntry, ActivityIndexProps, ResourceRecord, SharedProps } from '@halogenhq/core';
import { ActivityChanges } from '@/components/activity/activity-changes';
import { DataTable } from '@/components/table/data-table';
import AppLayout from '@/layouts/app-layout';
import { EmptyState } from '@/components/patterns/empty-state';
import { useTranslator } from '@/lib/i18n';
import type { PageLayout } from '@/types';

type Props = ActivityIndexProps;

// A row leads to its record's View page, or nowhere once the record is gone, and expands to the fields that its entry
// changed.
export default function Index({ resource, records, can, recordUrls, query }: Props) {
    return (
        <DataTable
            resource={resource}
            records={records}
            can={can}
            recordUrls={recordUrls}
            query={query}
            renderExpansion={entryChanges}
        />
    );
}

function entryChanges(record: ResourceRecord) {
    return <EntryChanges entry={record.entry as ActivityEntry} />;
}

function EntryChanges({ entry }: { entry: ActivityEntry }) {
    const t = useTranslator();
    return (
        <div className="px-4 py-3 group-data-[slot=item]/card:px-0 group-data-[slot=item]/card:pb-1">
            {entry.changes.length > 0 ? (
                <ActivityChanges changes={entry.changes} />
            ) : (
                <EmptyState size="compact" title={t('activity.no_changes')} titleAs="p" />
            )}
        </div>
    );
}

Index.layout = ({ resource }: Props & SharedProps): PageLayout => [
    AppLayout,
    {
        title: resource.navigationLabel,
        maxContentWidth: resource.maxContentWidth,
    },
];
