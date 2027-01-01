import type { Column, ColumnSummaries, RecordGroup, Resource, ResourceRecord } from '@halogenhq/core';
import { groupId, summarizers, type GroupedRows, type HeadingLevel } from '@halogenhq/core/table';
import type { Row } from '@tanstack/react-table';
import { Fragment, use, type ReactNode } from 'react';
import { Suspense } from '@/components/suspense';
import { SKELETON_ROWS } from '@/components/table/data-table-grid';
import { SummariesContext } from '@/components/table/late-props';
import { ListCardContext } from '@/components/table/list-frame';
import type { RowStateOf } from '@/components/table/use-rows-context';
import { Skeleton } from '@/components/ui/skeleton';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import type { ListFeatures } from '@/lib/table-features';

// A list's cards, on a phone or for a columns layout, load as they first show.
const DataTableCards = lazyExport(() => import('@/components/table/data-table-cards'), 'DataTableCards');
const DataTableGroupHeading = lazyExport(
    () => import('@/components/table/data-table-group-row'),
    'DataTableGroupHeading',
);
// As the table's rows of summaries do, with the first list whose columns summarize their values.
const GroupSummary = lazyExport(() => import('@/components/table/data-table-summary'), 'GroupSummary');
const CardsSummary = lazyExport(() => import('@/components/table/data-table-summary'), 'CardsSummary');
const CardsFooterSummary = lazyExport(() => import('@/components/table/data-table-summary'), 'CardsFooterSummary');

type Props = {
    resource: Resource;
    stateOf: RowStateOf;
    runs: GroupedRows<Row<ListFeatures, ResourceRecord>>[];
    isEmpty: boolean;
    selectable: boolean;
    loading: boolean;
    columns: Column[];
    linkColumn: string | undefined;
    isCollapsed: (group: RecordGroup | null) => boolean;
    groupProps: (group: RecordGroup) => {
        title: string;
        collapsible: boolean;
        collapsed: boolean;
        onToggle: () => void;
    };
    empty: ReactNode;
    // Under the heading that the cards stand under, the page's or the table's own.
    groupLevel: HeadingLevel;
    isBrief?: boolean;
};

// A list's records as cards, in place of the table's rows.
export function ListCards({
    resource,
    stateOf,
    runs,
    isEmpty,
    selectable,
    loading,
    columns,
    linkColumn,
    isCollapsed,
    groupProps,
    empty,
    groupLevel,
    isBrief,
}: Props) {
    const t = useTranslator();
    const summaries = use(SummariesContext);
    const isOnCard = use(ListCardContext);
    // One record to a line needs no boxes on the list's card, which rules part.
    const isLines = isOnCard && !resource.table.contentGrid && !resource.table.columnsLayout?.length;
    const placeholder = <CardsLoading label={t('table.loading', { label: resource.pluralModelLabel })} />;
    if (isEmpty)
        return loading ? placeholder : <div className={isOnCard ? 'border-t' : 'rounded-md border'}>{empty}</div>;
    const summarized = columns.filter((column) => summarizers(column).length > 0);
    const summed = (group: RecordGroup) =>
        summarized.length > 0 && !!group.summaries && Object.keys(group.summaries).length > 0;
    // As in the table, a single column's summary and a collapsed group's are in the group's heading.
    const inHeading = (group: RecordGroup) => summarized.length === 1 || isCollapsed(group);
    const headingSummary = (group: RecordGroup) =>
        summed(group) && inHeading(group) ? (
            <Suspense>
                <GroupSummary columns={summarized} values={group.summaries as ColumnSummaries} />
            </Suspense>
        ) : null;
    const groupSummaries = (group: RecordGroup) =>
        summed(group) && !inHeading(group) ? (
            <Suspense>
                <CardsSummary
                    columns={columns}
                    heading={groupProps(group).title}
                    headingShown={false}
                    isBand={isLines}
                    values={group.summaries as ColumnSummaries}
                />
            </Suspense>
        ) : null;
    const groups = (
        <>
            {runs.map((run, index) => (
                <Fragment key={run.group ? groupId(run.group) : `rows-${index}`}>
                    {run.group && (
                        <DataTableGroupHeading
                            level={groupLevel}
                            isBand={isLines}
                            summary={headingSummary(run.group)}
                            {...groupProps(run.group)}
                        />
                    )}
                    {!isCollapsed(run.group) && (
                        <DataTableCards
                            label={
                                run.group
                                    ? groupProps(run.group).title
                                    : (resource.table.heading ?? resource.navigationLabel)
                            }
                            cards={run.rows.map(stateOf)}
                            columns={columns}
                            layout={resource.table.columnsLayout}
                            grid={resource.table.contentGrid}
                            linkColumn={linkColumn}
                            selectable={selectable}
                            loading={loading}
                            isLines={isLines}
                            isBrief={isBrief}
                        />
                    )}
                    {run.group && groupSummaries(run.group)}
                </Fragment>
            ))}
        </>
    );
    return (
        <Suspense fallback={placeholder}>
            {isOnCard ? <div className={cn('flex flex-col border-t', !isLines && 'gap-4 p-4')}>{groups}</div> : groups}
            {summarized.length > 0 && summaries && (
                <Suspense>
                    <CardsFooterSummary columns={columns} label={resource.pluralModelLabel} summaries={summaries} />
                </Suspense>
            )}
        </Suspense>
    );
}

export function CardsLoading({ label }: { label: string }) {
    return (
        <div role="status" className={cn('flex flex-col gap-3', use(ListCardContext) && 'border-t p-4')}>
            <span className="sr-only">{label}</span>
            {Array.from({ length: SKELETON_ROWS }, (_, index) => (
                <Skeleton key={index} className="h-24 rounded-lg" />
            ))}
        </div>
    );
}
