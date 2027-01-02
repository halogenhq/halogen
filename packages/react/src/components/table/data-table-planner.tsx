import type { Planner, PlannerRow, RecordAbilities, Records, RecordUrls, Resource, TableQuery } from '@halogenhq/core';
import { periodTitle } from '@halogenhq/core/calendar';
import {
    countInLanes,
    createPlannerGrid,
    plannerLanes,
    plannerView,
    plannerViews,
    type PlannerGrid,
    type PlannerGridOptions,
} from '@halogenhq/core/planner';
import type { ListParams, RowState } from '@halogenhq/core/table';
import { firstDayOfWeek } from '@ui-sdk/core/date';
import { use, useEffectEvent, useId, useLayoutEffect, useRef, useState } from 'react';
import { RowsContext } from '@/components/table/data-table-cells';
import { drawPlanner } from '@/components/table/draw-planner';
import { ListCardContext } from '@/components/table/list-frame';
import { PeriodBar } from '@/components/table/period-bar';
import { useRecordWrite } from '@/hooks/use-record-write';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useLocale } from '@/lib/panel-context';

type Props = {
    resource: Resource;
    // The resource's address, which its records open under.
    base: string;
    panelPath: string;
    planner: Planner;
    plannerRows: PlannerRow[];
    records: Records;
    can: RecordAbilities;
    recordUrls: RecordUrls;
    // The list's query, which the links to its records carry.
    list: string | undefined;
    query: TableQuery;
    rows: RowState[];
    loading: boolean;
    // None when the user creates no record from the list.
    createUrl: string | null;
    onVisit: (changes: ListParams) => void;
    onPreview: (key: string) => void;
};

// A list's records over the hours or the days of a period, in a row for each related record, which the user moves, resizes
// and opens, and where they select a time for a new one.
export function DataTablePlanner({
    resource,
    base,
    panelPath,
    planner,
    plannerRows,
    records,
    can,
    recordUrls,
    list,
    query,
    rows,
    loading,
    createUrl,
    onVisit,
    onPreview,
}: Props) {
    const t = useTranslator();
    const { formattingLocale: locale, timeZone, direction } = useLocale();
    const { edit } = use(RowsContext)!;
    const onWrite = useRecordWrite(resource);
    const instructions = useId();
    const isOnCard = use(ListCardContext);
    const view = plannerView(planner, query);
    const date = query.date!;
    const weekStart = firstDayOfWeek(locale);
    const title = periodTitle(view, date, weekStart, locale);
    const lanes = plannerLanes(planner, plannerRows, resource.table.filters, query.filters, t('table.planner.blank'));
    const total = 'total' in records ? records.total : records.data.length;
    const shown = countInLanes(planner, lanes, records.data);
    return (
        <div
            className={cn(
                '@container/calendar flex flex-col',
                // The list's band of a phone's selection stands right above.
                isOnCard ? '[:not(.hidden)+&]:pt-3' : 'gap-3',
            )}
        >
            <PeriodBar
                title={title}
                views={plannerViews(planner)}
                view={view}
                date={date}
                onVisit={onVisit}
                onView={(next) => onVisit({ planner: next })}
            />
            <span id={instructions} hidden>
                {t(planner.end ? 'table.planner.instructions' : 'table.planner.instructions_move')}
            </span>
            <div
                role="group"
                aria-label={title}
                aria-busy={loading}
                className={cn(
                    isOnCard ? 'border-t' : 'overflow-clip rounded-xl border bg-card',
                    loading && 'opacity-60 transition-opacity duration-100',
                )}
            >
                {lanes.length > 0 ? (
                    <Grid
                        planner={planner}
                        resource={resource}
                        base={base}
                        panelPath={panelPath}
                        can={can}
                        recordUrls={recordUrls}
                        list={list}
                        edit={edit}
                        lanes={lanes}
                        rows={rows}
                        view={view}
                        date={date}
                        weekStart={weekStart}
                        locale={locale}
                        timeZone={timeZone}
                        rtl={direction === 'rtl'}
                        t={t}
                        instructions={instructions}
                        createUrl={createUrl}
                        onWrite={onWrite}
                        onPreview={onPreview}
                    />
                ) : (
                    <p className="px-4 py-12 text-center text-sm text-muted-foreground">{t('table.calendar.empty')}</p>
                )}
            </div>
            {total > shown && (
                <p role="status" className={cn('text-sm text-muted-foreground', isOnCard && 'px-4 py-3')}>
                    {t('table.calendar.capped', { shown, total })}
                </p>
            )}
        </div>
    );
}

// The grid draws in the browser alone, so the names of the rows hold its place until it has.
function Grid(options: PlannerGridOptions<RowState>) {
    const target = useRef<HTMLDivElement>(null);
    const grid = useRef<PlannerGrid<RowState>>(null);
    const [isDrawn, setDrawn] = useState(false);
    const create = useEffectEvent(() => createPlannerGrid(target.current!, drawPlanner, options));
    useLayoutEffect(() => {
        const created = create();
        grid.current = created;
        setDrawn(true);
        return () => {
            grid.current = null;
            created.destroy();
        };
    }, []);
    useLayoutEffect(() => grid.current?.setOptions(options));
    return (
        <>
            <div ref={target} />
            {!isDrawn && (
                <ul className="divide-y pt-9">
                    {options.lanes.map(({ key, label }) => (
                        <li key={key} className="flex h-14 items-center px-4 text-sm font-medium">
                            <bdi className="min-w-0 truncate">{label}</bdi>
                        </li>
                    ))}
                </ul>
            )}
        </>
    );
}
