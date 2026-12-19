import { recordUrl, type ResourceRecord, type TableWidgetData } from '@halogenhq/core';
import type { ListParams } from '@halogenhq/core/table';
import { Link } from '@inertiajs/react';
import { useMemo } from 'react';
import { controlSurface } from '@/components/fields/control-state';
import { DataTable } from '@/components/table/data-table';
import type { EmbeddedTable } from '@/components/table/data-table-props';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { usePanel } from '@/lib/panel-context';

type Props = {
    data: TableWidgetData;
    heading?: string;
    // The resource's list with the table's query.
    listUrl?: string;
    namespace: string;
    source: { visit: (params: ListParams) => void; loading: boolean };
    // In an answer, whose panel leaves it its rows, its sort and its pages. The search, the filters, View and **Open
    // the list** are on the screen's page.
    inAnswer: boolean;
};

// A screen's table pages, sorts, searches and filters in place, on no page's props, and its rows open their records.
// Its actions stay on the list, which **Open the list** leads to with the same query.
export function ScreenTable({ data, heading, listUrl, namespace, source, inAnswer }: Props) {
    const t = useTranslator();
    const panel = usePanel();
    // The part's query names its tab, so the list's tabs, which would show All over a filtered part, stay on the list.
    const resource = useMemo(
        () => ({
            ...data.resource,
            table: { ...data.resource.table, tabs: undefined, ...(heading ? { heading, description: undefined } : {}) },
        }),
        [data.resource, heading],
    );
    const base = `${panel.path}/${resource.slug}`;
    const embedded: EmbeddedTable = {
        namespace,
        prop: '',
        withoutPagination: !data.paginated,
        withoutToolbar: inAnswer,
        recordUrl: (record: ResourceRecord) => recordUrl(base, resource, record),
        runnerFor: () => NO_RUNNER,
        url: base,
        runner: NO_RUNNER,
        source,
        // An answer's parts sit under its screen's title, as the other parts' headings do.
        headingLevel: inAnswer ? 'h5' : 'h2',
        actions: listUrl && !inAnswer && (
            <Button variant="outline" className={cn('h-control', controlSurface)} render={<Link href={listUrl} />}>
                {t('screens.open_list')}
            </Button>
        ),
    };
    return (
        <DataTable
            resource={resource}
            records={data.records}
            can={data.can}
            query={data.query}
            summaries={data.summaries}
            embedded={embedded}
        />
    );
}

const NO_RUNNER = { run: () => {}, running: null, modal: null };
