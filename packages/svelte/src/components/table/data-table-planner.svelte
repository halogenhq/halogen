<script lang="ts">
    import type {
        Planner,
        PlannerRow,
        RecordAbilities,
        Records,
        RecordUrls,
        Resource,
        TableQuery,
    } from '@halogenhq/core';
    import { periodTitle } from '@halogenhq/core/calendar';
    import {
        countInLanes,
        plannerLanes,
        plannerView,
        plannerViews,
        type PlannerGridOptions,
    } from '@halogenhq/core/planner';
    import type { ListParams, RowState } from '@halogenhq/core/table';
    import { firstDayOfWeek } from '@ui-sdk/core/date';
    import { useRows } from '@/components/table/data-table-cells';
    import { useIsOnCard } from '@/components/table/list-frame';
    import PeriodBar from '@/components/table/period-bar.svelte';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { useLocale } from '@/lib/panel-context.svelte';
    import { useRecordWrite } from '@/lib/use-record-write.svelte';
    import PlannerGrid from './data-table-planner/planner-grid.svelte';

    // A list's records over the hours or the days of a period, in a row for each related record, which the user moves,
    // resizes and opens, and where they select a time for a new one.
    let {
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
    }: {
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
    } = $props();

    const t = useTranslator();
    const place = useLocale();
    const { edit } = useRows();
    const onWrite = useRecordWrite(() => resource);
    const instructions = $props.id();
    const isOnCard = useIsOnCard();
    const locale = $derived(place.current.formattingLocale);
    const view = $derived(plannerView(planner, query));
    const date = $derived(query.date!);
    const weekStart = $derived(firstDayOfWeek(locale));
    const title = $derived(periodTitle(view, date, weekStart, locale));
    const lanes = $derived(
        plannerLanes(planner, plannerRows, resource.table.filters, query.filters, t('table.planner.blank')),
    );
    const total = $derived('total' in records ? records.total : records.data.length);
    const shown = $derived(countInLanes(planner, lanes, records.data));
    const options = $derived<PlannerGridOptions<RowState>>({
        planner,
        resource,
        base,
        panelPath,
        can,
        recordUrls,
        list,
        edit,
        lanes,
        rows,
        view,
        date,
        weekStart,
        locale,
        timeZone: place.current.timeZone,
        rtl: place.current.direction === 'rtl',
        t,
        instructions,
        createUrl,
        onWrite,
        onPreview,
    });
</script>

<!-- The list's band of a phone's selection stands right above. -->
<div class={cn('@container/calendar flex flex-col', isOnCard ? '[:not(.hidden)+&]:pt-3' : 'gap-3')}>
    <PeriodBar
        {title}
        views={plannerViews(planner)}
        {view}
        {date}
        {onVisit}
        onView={(next) => onVisit({ planner: next })}
    />
    <span id={instructions} hidden>
        {t(planner.end ? 'table.planner.instructions' : 'table.planner.instructions_move')}
    </span>
    <div
        class={cn(
            isOnCard ? 'border-t' : 'overflow-clip rounded-xl border bg-card',
            loading && 'opacity-60 transition-opacity duration-100',
        )}
        role="group"
        aria-label={title}
        aria-busy={loading}
    >
        {#if lanes.length > 0}
            <PlannerGrid {options} />
        {:else}
            <p class="px-4 py-12 text-center text-sm text-muted-foreground">{t('table.calendar.empty')}</p>
        {/if}
    </div>
    {#if total > shown}
        <p class={cn('text-sm text-muted-foreground', isOnCard && 'px-4 py-3')} role="status">
            {t('table.calendar.capped', { shown, total })}
        </p>
    {/if}
</div>
