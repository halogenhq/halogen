import { recordUrl, type ResourceRecord, type TableWidgetData } from '@halogenhq/core';
import { widgetListUrl } from '@halogenhq/core/table';
import { Link, usePage } from '@inertiajs/react';
import { useMemo } from 'react';
import { useActionRunner } from '@/components/actions/action-runner';
import { Button } from '@/components/patterns/button';
import { DataTable } from '@/components/table/data-table';
import { RenderHook } from '@/components/render-hook';
import { useTranslator } from '@/lib/i18n';

type Props = {
    data: TableWidgetData;
    name: string;
    prop: string;
    // In the place of the table's own.
    heading?: string | null;
    description?: string | null;
};

// The table's state lives under the widget's `name` in the page's query string, as `latest-posts[page]=2`, and its
// visits reload the widget's prop alone.
export function TableWidget({ data, name, prop, heading, description }: Props) {
    const t = useTranslator();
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
    const list = widgetListUrl(data);
    const base = `${panel.path}/${resource.slug}`;
    // The record actions run under the resource's URL, as they would on its list, and open their modals here. A run
    // reloads the widget and the navigation's badges alone, rather than every widget.
    const runner = useActionRunner({
        slug: resource.slug,
        resourceUrl: base,
        defaults: { only: [prop, 'navigationBadges'] },
    });
    return (
        <div className="flex flex-col gap-3 md:gap-5">
            <RenderHook hook="tableWidgetStart" />
            <DataTable
                resource={resource}
                records={data.records}
                can={data.can}
                recordActions={data.recordActions}
                recordUrls={data.recordUrls}
                query={data.query}
                plannerRows={data.plannerRows}
                summaries={data.summaries}
                embedded={{
                    namespace: name,
                    prop,
                    isCard: true,
                    withoutPagination: !data.paginated,
                    rows: 'page',
                    recordUrl: (record: ResourceRecord) => recordUrl(base, resource, record),
                    runnerFor: () => runner,
                    url: base,
                    runner,
                    headingEnd: list && (
                        <Button variant="ghost" size="sm" className="-my-1 -me-2.75" render={<Link href={list} />}>
                            {t('screens.open_list')}
                        </Button>
                    ),
                }}
            />
            <RenderHook hook="tableWidgetEnd" />
            {runner.modal}
        </div>
    );
}
