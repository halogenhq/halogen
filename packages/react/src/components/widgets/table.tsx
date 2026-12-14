import { recordUrl, type ResourceRecord, type TableWidgetData } from '@halogenhq/core';
import { usePage } from '@inertiajs/react';
import { useMemo } from 'react';
import { useActionRunner } from '@/components/actions/action-runner';
import { DataTable } from '@/components/table/data-table';
import { RenderHook } from '@/components/render-hook';

type Props = {
    data: TableWidgetData;
    name: string;
    prop: string;
    /** The widget's heading and description, which head its table in the place of the table's own. */
    heading?: string | null;
    description?: string | null;
};

/**
 * A table widget: its resource's table under the widget's heading, with the record actions that the widget offers,
 * whose state lives under the widget's `name` in the page's query string, as `latest-posts[page]=2`, and whose visits
 * reload the widget's prop alone, between the `tableWidgetStart` and `tableWidgetEnd` render hooks. A table without
 * pagination shows its first records, with no pager.
 */
export function TableWidget({ data, name, prop, heading, description }: Props) {
    const { panel } = usePage().props;
    const resource = useMemo(
        () =>
            heading
                ? {
                      ...data.resource,
                      table: { ...data.resource.table, heading, description: description ?? undefined },
                  }
                : data.resource,
        [data.resource, heading, description],
    );
    const base = `${panel.path}/${resource.slug}`;
    // The record actions run under the resource's URL, as they would on its list, and open their modals here, with the
    // record from the list. A run reloads the widget and the navigation's badges alone, rather than every widget.
    const runner = useActionRunner(resource.slug, base, undefined, undefined, {
        only: [prop, 'navigationBadges'],
        modalFrom: base,
    });
    return (
        <>
            <RenderHook hook="tableWidgetStart" />
            <DataTable
                resource={resource}
                records={data.records}
                can={data.can}
                recordActions={data.recordActions}
                query={data.query}
                embedded={{
                    namespace: name,
                    prop,
                    withoutPagination: !data.paginated,
                    recordUrl: (record: ResourceRecord) => recordUrl(base, resource, record),
                    runnerFor: () => runner,
                    url: base,
                    runner,
                }}
            />
            <RenderHook hook="tableWidgetEnd" />
            {runner.modal}
        </>
    );
}
