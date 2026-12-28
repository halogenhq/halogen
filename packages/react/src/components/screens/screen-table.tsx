import {
    listUrl as listAddress,
    recordUrl,
    type Records,
    type ResourceRecord,
    type TableWidgetData,
} from '@halogenhq/core';
import { tableRange } from '@halogenhq/core/screens';
import type { ListParams } from '@halogenhq/core/table';
import { Link } from '@inertiajs/react';
import { useLayoutEffect, useMemo, useRef, useState } from 'react';
import { DataTable } from '@/components/table/data-table';
import type { EmbeddedTable } from '@/components/table/data-table-props';
import { Button } from '@/components/patterns/button';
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
    const { ref, isNarrow } = useNarrow();
    const base = `${panel.path}/${resource.slug}`;
    const embedded: EmbeddedTable = {
        namespace,
        prop: '',
        withoutPagination: !data.paginated || hasOnePage(data.records),
        withoutToolbar: inAnswer,
        isCard: !inAnswer,
        isOnCard: inAnswer,
        isNarrow: inAnswer && isNarrow,
        rows: 'page',
        recordUrl: (record: ResourceRecord) => recordUrl(base, resource, record),
        runnerFor: () => NO_RUNNER,
        url: listAddress(panel.path, resource),
        runner: NO_RUNNER,
        source,
        // An answer's parts sit under its screen's title, as the other parts' headings do.
        headingLevel: inAnswer ? 'h5' : 'h2',
        // What an answer without a pager shows of its records, or the way to a page's list.
        headingEnd: inAnswer
            ? resource.table.heading &&
              !data.paginated && (
                  <p className="shrink-0 text-sm text-muted-foreground tabular-nums">{tableRange(data, t)}</p>
              )
            : listUrl && (
                  <Button variant="ghost" size="sm" className="-my-1 -me-2.75" render={<Link href={listUrl} />}>
                      {t('screens.open_list')}
                  </Button>
              ),
    };
    return (
        <div ref={ref}>
            <DataTable
                resource={resource}
                records={data.records}
                can={data.can}
                recordUrls={data.recordUrls}
                query={data.query}
                summaries={data.summaries}
                embedded={embedded}
            />
        </div>
    );
}

// In an answer narrower than this, whose panel the user sizes, a record is a line rather than a table's row.
const TABLE_FROM = 480;

function useNarrow() {
    const ref = useRef<HTMLDivElement>(null);
    const [isNarrow, setNarrow] = useState(true);
    useLayoutEffect(() => {
        const element = ref.current!;
        const measure = () => setNarrow(element.clientWidth < TABLE_FROM);
        measure();
        const observer = new ResizeObserver(measure);
        observer.observe(element);
        return () => observer.disconnect();
    }, []);
    return { ref, isNarrow };
}

const hasOnePage = (records: Records) => 'last_page' in records && records.last_page <= 1;

const NO_RUNNER = { run: () => {}, running: null, modal: null };
