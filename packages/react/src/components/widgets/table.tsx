import { recordUrl, type RelationManagerTable, type ResourceRecord } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { useMemo } from 'react';
import { useActionRunner } from '@/components/actions/action-runner';
import { DataTable } from '@/components/data-table';

type Props = {
    data: RelationManagerTable;
    name: string;
    prop: string;
    /** The widget's heading and description, which head its table in the place of the table's own. */
    heading?: string | null;
    description?: string | null;
};

/**
 * A table widget: its resource's table, read-only, under the widget's heading, whose state lives under the widget's
 * `name` in the page's query string, as `latest-posts[page]=2`, and whose visits reload the widget's prop alone.
 */
export function TableWidget({ data, name, prop, heading, description }: Props) {
    const { panel } = usePage().props;
    const resource = useMemo(
        () =>
            heading
                ? { ...data.resource, table: { ...data.resource.table, heading, description: description ?? null } }
                : data.resource,
        [data.resource, heading, description],
    );
    const base = `${panel.path}/${resource.slug}`;
    // The widget's table has no actions, so its runner never runs one.
    const runner = useActionRunner(resource.slug, base);
    return (
        <DataTable
            resource={resource}
            records={data.records}
            can={data.can}
            recordActions={data.recordActions}
            query={data.query}
            embedded={{
                namespace: name,
                prop,
                recordUrl: (record: ResourceRecord) => recordUrl(base, resource, record),
                runnerFor: () => runner,
                url: base,
                runner,
            }}
        />
    );
}
