<script setup lang="ts">
import type { Planner, PlannerRow, RecordAbilities, Records, RecordUrls, Resource, TableQuery } from '@halogenhq/core';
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
import { computed, useId } from 'vue';
import { useRows } from '@/components/table/data-table-cells';
import { useIsOnCard } from '@/components/table/list-frame';
import PeriodBar from '@/components/table/period-bar.vue';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useLocale } from '@/lib/panel-context';
import { useRecordWrite } from '@/lib/use-record-write';
import PlannerGrid from './planner-grid.vue';

// A list's records over the hours or the days of a period, in a row for each related record, which the user moves, resizes
// and opens, and where they select a time for a new one.
const props = defineProps<{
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
}>();
const emit = defineEmits<{ visit: [changes: ListParams]; preview: [key: string] }>();
const t = useTranslator();
const place = useLocale();
const { edit } = useRows();
const onWrite = useRecordWrite(() => props.resource);
const instructions = useId();
const isOnCard = useIsOnCard();
const locale = computed(() => place.value.formattingLocale);
const view = computed(() => plannerView(props.planner, props.query));
const date = computed(() => props.query.date!);
const weekStart = computed(() => firstDayOfWeek(locale.value));
const title = computed(() => periodTitle(view.value, date.value, weekStart.value, locale.value));
const lanes = computed(() =>
    plannerLanes(
        props.planner,
        props.plannerRows,
        props.resource.table.filters,
        props.query.filters,
        t('table.planner.blank'),
    ),
);
const total = computed(() => ('total' in props.records ? props.records.total : props.records.data.length));
const shown = computed(() => countInLanes(props.planner, lanes.value, props.records.data));
const options = computed((): PlannerGridOptions<RowState> => ({
    planner: props.planner,
    resource: props.resource,
    base: props.base,
    panelPath: props.panelPath,
    can: props.can,
    recordUrls: props.recordUrls,
    list: props.list,
    edit,
    lanes: lanes.value,
    rows: props.rows,
    view: view.value,
    date: date.value,
    weekStart: weekStart.value,
    locale: locale.value,
    timeZone: place.value.timeZone,
    rtl: place.value.direction === 'rtl',
    t,
    instructions,
    createUrl: props.createUrl,
    onWrite,
    onPreview: (key) => emit('preview', key),
}));
</script>

<template>
    <!-- The list's band of a phone's selection stands right above. -->
    <div :class="cn('@container/calendar flex flex-col', isOnCard ? '[:not(.hidden)+&]:pt-3' : 'gap-3')">
        <PeriodBar
            :title="title"
            :views="plannerViews(planner)"
            :view="view"
            :date="date"
            @visit="(changes) => emit('visit', changes)"
            @view="(next) => emit('visit', { planner: next })"
        />
        <span :id="instructions" hidden>{{
            t(planner.end ? 'table.planner.instructions' : 'table.planner.instructions_move')
        }}</span>
        <div
            role="group"
            :aria-label="title"
            :aria-busy="loading"
            :class="
                cn(
                    isOnCard ? 'border-t' : 'overflow-clip rounded-xl border bg-card',
                    loading && 'opacity-60 transition-opacity duration-100',
                )
            "
        >
            <PlannerGrid v-if="lanes.length > 0" :options="options" />
            <p v-else class="px-4 py-12 text-center text-sm text-muted-foreground">{{ t('table.calendar.empty') }}</p>
        </div>
        <p v-if="total > shown" role="status" :class="cn('text-sm text-muted-foreground', isOnCard && 'px-4 py-3')">
            {{ t('table.calendar.capped', { shown, total }) }}
        </p>
    </div>
</template>
