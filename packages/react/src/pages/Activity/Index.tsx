import type { ActivityEntry, ActivityIndexProps, SharedProps } from '@halogenhq/core';
import { ActivityChanges } from '@/components/activity-timeline';
import { DataTable } from '@/components/table/data-table';
import { useTranslator } from '@/lib/i18n';
import type { LayoutProps } from '@/types';

type Props = ActivityIndexProps;

/**
 * The panel's activity log: its entries in a table, newest first, which filters them by user, resource, event and
 * date, and searches them by record key. A row leads to its record's View page, or nowhere once the record is gone,
 * and expands to the fields that its entry changed.
 */
export default function Index({ resource, records, can, recordUrls, query }: Props) {
    return (
        <DataTable
            resource={resource}
            records={records}
            can={can}
            recordUrls={recordUrls}
            query={query}
            renderExpansion={(record) => <EntryChanges entry={record.entry as ActivityEntry} />}
        />
    );
}

function EntryChanges({ entry }: { entry: ActivityEntry }) {
    const t = useTranslator();
    return (
        <div className="px-4 py-3">
            {entry.changes.length > 0 ? (
                <ActivityChanges changes={entry.changes} />
            ) : (
                <p className="text-sm text-muted-foreground">{t('activity.no_changes')}</p>
            )}
        </div>
    );
}

Index.layout = ({ resource }: Props & SharedProps): LayoutProps => ({
    title: resource.navigationLabel,
    maxContentWidth: resource.maxContentWidth,
});
