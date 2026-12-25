<script setup lang="ts">
import FullCalendar, { type CalendarOptions, type EventInput } from '@fullcalendar/vue3';
import {
    colorClass,
    isPanelUrl,
    recordTitle,
    type Calendar,
    type RecordAbilities,
    type Records,
    type RecordUrls,
    type Resource,
    type TableQuery,
} from '@halogenhq/core';
import {
    CALENDAR_VIEWS,
    calendarZone,
    dayAfter,
    dayBefore,
    daysSlot,
    dayText,
    keyStep,
    momentOf,
    movedSpan,
    periodTitle,
    placedSpan,
    resizedSpan,
    slotUrl,
    SNAP_MINUTES,
    spanOf,
    spanWords,
    spanWrite,
    startsWithin,
    steppedDate,
    takesDay,
    withSpan,
    type CalendarSpan,
} from '@halogenhq/core/calendar';
import { nativeText } from '@halogenhq/core/date-time';
import { rowTarget, type ListParams } from '@halogenhq/core/table';
import { router } from '@inertiajs/vue3';
import { ChevronLeftIcon, ChevronRightIcon } from '@lucide/vue';
import { announce } from '@ui-sdk/core';
import { firstDayOfWeek } from '@ui-sdk/core/date';
import { computed, shallowRef, useId, useTemplateRef, watch, watchPostEffect } from 'vue';
import { Button } from '@/components/patterns/button';
import { Segment, Segmented } from '@/components/patterns/segmented';
import { useRows, type RowState } from '@/components/table/data-table-cells';
import { useIsOnCard } from '@/components/table/list-frame';
import { ButtonGroup } from '@/components/ui/button-group';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useLocale } from '@/lib/panel-context';
import { useKept } from '@/lib/use-kept';
import { useRecordWrite } from '@/lib/use-record-write';
import { appearance, DAY_GRIDS, FC_VIEWS, plugins, sizes } from './appearance';
import DayNumber from './day-number.vue';
import MarkedDay from './marked-day.vue';
import { useMonthRoom } from './use-month-room';

// A record that the user moves with the keyboard, from where it was to where it is.
type Held = { key: string; from: CalendarSpan; to: CalendarSpan };

const NO_EVENTS: EventInput[] = [];

// A list's records on the days that they take, which the user moves, resizes and opens, and where they select a time for
// a new one. The days come with the records, so the calendar draws again for each period.
const { resource, base, panelPath, calendar, records, can, recordUrls, list, query, rows, loading, createUrl } =
    defineProps<{
        resource: Resource;
        // The resource's address, which its records open under.
        base: string;
        panelPath: string;
        calendar: Calendar;
        records: Records;
        can: RecordAbilities;
        recordUrls: RecordUrls;
        // The list's query, which the links to its records carry.
        list: string | undefined;
        // Its view is the one that the user chose, if any.
        query: TableQuery;
        rows: RowState[];
        loading: boolean;
        // None when the user creates no record from the list.
        createUrl: string | null;
    }>();
const emit = defineEmits<{ visit: [changes: ListParams]; preview: [key: string] }>();
const t = useTranslator();
const place = useLocale();
const locale = computed(() => place.value.formattingLocale);
const { edit } = useRows();
const write = useRecordWrite(() => resource);
const instructions = useId();
const isOnCard = useIsOnCard();
const room = useMonthRoom(useTemplateRef<HTMLElement>('frame'));
const view = computed(() => query.calendar ?? calendar.defaultView ?? (room.value.opensNarrow ? 'agenda' : 'month'));
const color = computed(() => calendar.color ?? 'primary');
const isNarrow = computed(() => room.value.isNarrow);
const marksDays = computed(() => view.value === 'month' && isNarrow.value);
const date = computed(() => query.date!);
const timed = computed(() => !calendar.withoutTime && (view.value === 'week' || view.value === 'day'));
const zone = computed(() => calendarZone(calendar, place.value.timeZone));
const weekStart = computed(() => firstDayOfWeek(locale.value));
const states = computed(() => new Map(rows.map((row) => [row.key, row])));

const held = shallowRef<Held | null>(null);
let days: { start: Date; end: Date } | null = null;
const grid = useTemplateRef<HTMLElement>('grid');
const events = new WeakMap<Element, string>();
// The event that holds the focus, which the calendar draws anew as its record changes.
let focused: string | null = null;

const canWrite = (row: RowState, column: string | undefined) => !!column && edit(row, column) !== null;
function canMove(row: RowState) {
    const { end } = spanOf(calendar, row.record) ?? { end: null };
    return !calendar.withoutMoves && canWrite(row, calendar.start) && (end === null || canWrite(row, calendar.end));
}
const canResize = (row: RowState) => !calendar.withoutMoves && canWrite(row, calendar.end);
const titleOf = ({ record }: RowState) =>
    calendar.title ? String(record[calendar.title] ?? '') : recordTitle(resource, record);
const previews = (row: RowState) => resource.table.recordClick === 'preview' && row.clicks;
const page = computed(() => ({ ...resource, table: { ...resource.table, recordClick: undefined } }));
const targetOf = (row: RowState) =>
    previews(row)
        ? null
        : rowTarget({ resource: page.value, record: row.record, base, panelPath, recordUrls, can, list });

// The calendar draws every event anew for another array, which `keepSame` keeps as a record's value alone.
const kept = useKept(() => ({
    events: rows.flatMap((row): EventInput[] => {
        const span = held.value?.key === row.key ? held.value.to : spanOf(calendar, row.record);
        if (!span) return [];
        const url = targetOf(row)?.url;
        return [
            {
                id: row.key,
                title: titleOf(row),
                start: span.start,
                end: (calendar.withoutTime ? span.end && dayAfter(span.end) : span.end) ?? undefined,
                allDay: !!calendar.withoutTime,
                url,
                interactive: !!url || previews(row),
                startEditable: canMove(row),
                durationEditable: canResize(row),
            },
        ];
    }),
}));
const shown = computed(() => kept.value.events);

const rowsOn = (day: Date) =>
    rows.filter((row) => {
        const span = spanOf(calendar, row.record);
        return !!span && takesDay(calendar, span, dayText(day, zone.value), zone.value);
    });
const wordsOf = (span: CalendarSpan) => spanWords(calendar, span, zone.value, locale.value);

function save(key: string, to: CalendarSpan): boolean {
    const row = states.value.get(key);
    const from = row && spanOf(calendar, row.record);
    const change = from && spanWrite(calendar, from, to);
    const cell = change && edit(row, change.column);
    if (!cell) return false;
    write({
        method: 'patch',
        url: cell.url,
        data: () => ({ ...change.body, version: cell.version() ?? null }),
        optimistic: (props) => ({
            records: withSpan(props.records as Records, calendar, resource.recordRouteKeyName, key, to),
        }),
    });
    return true;
}

function open(key: string, click: MouseEvent) {
    const row = states.value.get(key);
    if (!row) return;
    if (previews(row)) return emit('preview', key);
    const target = targetOf(row);
    const newTab = click.metaKey || click.ctrlKey || click.shiftKey;
    if (!target || newTab || !isPanelUrl(target.url, panelPath)) return;
    click.preventDefault();
    router.visit(
        target.url,
        target.only ? { only: target.only, preserveState: true, preserveScroll: true } : undefined,
    );
}

function release(message: 'drop' | 'cancel') {
    if (!held.value) return;
    const { key, from, to } = held.value;
    announce(
        t(`table.calendar.${message}`, {
            label: titleOf(states.value.get(key)!),
            when: wordsOf(message === 'drop' ? to : from),
        }),
    );
    if (message === 'drop') save(key, to);
    held.value = null;
}
function grab(event: KeyboardEvent) {
    const element = (event.target as Element).closest('[data-event]');
    const row = states.value.get((element && events.get(element)) ?? '');
    const span = row && spanOf(calendar, row.record);
    if (held.value || event.key !== ' ' || !span || !canMove(row)) return;
    event.preventDefault();
    held.value = { key: row.key, from: span, to: span };
    announce(t('table.calendar.grab', { label: titleOf(row), when: wordsOf(span) }));
}
function onHeldKey(event: KeyboardEvent) {
    const row = held.value && states.value.get(held.value.key);
    if (!row || event.altKey || event.ctrlKey || event.metaKey || event.key === 'Shift') return;
    if (event.key === 'Tab') return release('cancel');
    event.preventDefault();
    event.stopPropagation();
    if (event.key === ' ' || event.key === 'Enter') return release('drop');
    if (event.key === 'Escape') return release('cancel');
    const step = keyStep(event.key, view.value, timed.value, place.value.direction === 'rtl');
    if (!step || (event.shiftKey && !canResize(row))) return;
    const to = event.shiftKey
        ? resizedSpan(calendar, held.value!.to, step, zone.value)
        : movedSpan(calendar, held.value!.to, step, zone.value);
    if (!to || (days && !startsWithin(to, days))) return;
    held.value = { ...held.value!, to };
    announce(t('table.calendar.move', { label: titleOf(row), when: wordsOf(to) }));
}
const cancel = () => release('cancel');
const isHolding = computed(() => held.value !== null);
// The calendar draws a record that moves to another day as another element, which leaves the keys to the document until
// the new one takes the focus. After the key that grabs, which the document sees first otherwise.
watchPostEffect((onCleanup) => {
    if (!isHolding.value) return;
    const options = { capture: true };
    document.addEventListener('keydown', onHeldKey, options);
    document.addEventListener('pointerdown', cancel, options);
    onCleanup(() => {
        document.removeEventListener('keydown', onHeldKey, options);
        document.removeEventListener('pointerdown', cancel, options);
    });
});
watch(
    [shown, view],
    (_now, _before, onCleanup) => {
        const key = focused;
        if (key === null) return;
        // The calendar measures a new element before it shows it, so the focus waits for that.
        let frame = 0;
        const refocus = (frames: number) => {
            if (document.activeElement !== document.body || frames === 0) return;
            const drawn = grid.value?.querySelectorAll<HTMLElement>('[data-event]') ?? [];
            [...drawn].find((element) => events.get(element) === key)?.focus();
            frame = requestAnimationFrame(() => refocus(frames - 1));
        };
        frame = requestAnimationFrame(() => refocus(10));
        onCleanup(() => cancelAnimationFrame(frame));
    },
    { flush: 'post' },
);
const onFocus = ({ target }: FocusEvent) => (focused = events.get(target as Element) ?? null);
const onBlur = ({ relatedTarget }: FocusEvent) => {
    if (relatedTarget) focused = null;
};

const total = computed(() => ('total' in records ? records.total : records.data.length));
const title = computed(() => periodTitle(view.value, date.value, weekStart.value, locale.value));

const options = computed((): CalendarOptions => ({
    ...appearance,
    ...sizes(view.value),
    blockEventClass: cn(
        'border text-foreground hover:brightness-97 dark:hover:brightness-110',
        colorClass(color.value, 'event'),
    ),
    plugins,
    headerToolbar: false,
    initialView: !timed.value && view.value !== 'agenda' ? DAY_GRIDS[view.value] : FC_VIEWS[view.value],
    initialDate: date.value,
    now: () => nativeText(new Date().toISOString(), {}, place.value.timeZone, 19),
    timeZone: zone.value,
    locale: locale.value,
    direction: place.value.direction,
    firstDay: weekStart.value,
    height: timed.value ? '70svh' : 'auto',
    fixedWeekCount: false,
    dayMaxEvents: view.value === 'month' ? 3 : false,
    moreLinkClick: (more) => {
        emit('visit', { calendar: 'day', date: dayText(more.date, zone.value) });
        return 'none';
    },
    moreLinkText: (count) => t('table.calendar.more', { count }),
    allDaySlot: false,
    nowIndicator: true,
    scrollTime: '08:00',
    slotDuration: '00:30',
    snapDuration: { minutes: SNAP_MINUTES },
    defaultTimedEventDuration: '01:00',
    forceEventDuration: true,
    eventDisplay: 'block',
    noEventsText: t('table.calendar.empty'),
    allDayText: t('table.calendar.all_day'),
    events: marksDays.value ? NO_EVENTS : shown.value,
    dayHeaderFormat: { weekday: 'short', ...(view.value !== 'month' && { day: 'numeric' }) },
    eventTimeFormat: { hour: 'numeric', minute: '2-digit', meridiem: 'short' },
    dayHeaderAlign: view.value === 'month' && !isNarrow.value ? 'start' : 'center',
    navLinks: marksDays.value,
    navLinkHint: (text, day) => {
        const titles = rowsOn(day).map(titleOf);
        return titles.length > 0 ? t('table.calendar.show_day', { date: text, titles: titles.join(', ') }) : text;
    },
    navLinkDayClick: (day) => {
        // The day's first record takes the focus, and the scroll, in the agenda.
        focused = rowsOn(day)[0]?.key ?? null;
        emit('visit', { calendar: 'agenda', date: dayText(day, zone.value) });
    },
    listDayFormat: { weekday: 'long', day: 'numeric' },
    listDayAltFormat: { month: 'short', year: 'numeric' },
    datesSet: ({ start, end }) => {
        days = { start, end };
    },
    viewDidMount: ({ el }) => {
        // Without an event to focus, the keyboard has nothing else to scroll the hours with.
        for (const hours of timed.value ? el.querySelectorAll<HTMLElement>('div') : []) {
            if (getComputedStyle(hours).overflowY !== 'auto') continue;
            hours.tabIndex = 0;
            // The table's rows may not sit in a focusable element that is no part of the table.
            hours.closest('[role="rowgroup"]')?.setAttribute('role', 'none');
            hours.setAttribute('role', 'rowgroup');
            hours.classList.add('focus-visible:outline-2', 'focus-visible:-outline-offset-2');
            hours.classList.add('focus-visible:outline-ring');
        }
    },
    eventDidMount: ({ el, event, isMirror }) => {
        if (isMirror) return;
        const row = states.value.get(event.id);
        el.dataset.event = '';
        events.set(el, event.id);
        if (row && canMove(row)) el.setAttribute('aria-describedby', instructions);
        if (row && el.tabIndex === 0 && el.tagName !== 'A') el.setAttribute('role', 'button');
    },
    eventClick: ({ event, jsEvent }) => open(event.id, jsEvent),
    eventDrop: ({ event, revert }) => {
        const to = placedSpan(calendar, event);
        const { end } = spanOf(calendar, states.value.get(event.id)!.record)!;
        if (!save(event.id, end === null ? { ...to, end } : to)) revert();
    },
    eventResize: ({ event, revert }) => {
        const { start } = spanOf(calendar, states.value.get(event.id)!.record)!;
        if (!save(event.id, { ...placedSpan(calendar, event), start })) revert();
    },
    selectable: createUrl !== null,
    selectMirror: true,
    select: ({ start, startStr, end, endStr, allDay }) => {
        const slot = allDay
            ? daysSlot(calendar, startStr.slice(0, 10), dayBefore(endStr.slice(0, 10)), zone.value)
            : { start: momentOf(calendar, start, startStr), end: momentOf(calendar, end, endStr) };
        router.visit(slotUrl(createUrl!, calendar, slot, zone.value));
    },
}));
</script>

<template>
    <!-- The list's band of a phone's selection stands right above. -->
    <div ref="frame" :class="cn('@container/calendar flex flex-col', isOnCard ? '[:not(.hidden)+&]:pt-3' : 'gap-3')">
        <div :class="cn('flex flex-wrap items-center gap-x-3 gap-y-2', isOnCard && 'px-4 pb-3')">
            <p aria-live="polite" class="me-auto text-base font-medium first-letter:uppercase">{{ title }}</p>
            <ButtonGroup>
                <Button
                    variant="outline"
                    size="icon"
                    :aria-label="t('table.calendar.previous')"
                    @click="emit('visit', { date: steppedDate(view, date, -1) })"
                >
                    <ChevronLeftIcon aria-hidden="true" class="rtl:rotate-180" />
                </Button>
                <Button variant="outline" @click="emit('visit', { date: undefined })">
                    {{ t('table.calendar.today') }}
                </Button>
                <Button
                    variant="outline"
                    size="icon"
                    :aria-label="t('table.calendar.next')"
                    @click="emit('visit', { date: steppedDate(view, date, 1) })"
                >
                    <ChevronRightIcon aria-hidden="true" class="rtl:rotate-180" />
                </Button>
            </ButtonGroup>
            <Segmented
                :aria-label="t('table.calendar.view')"
                class="@max-xl/calendar:w-full"
                :value="view"
                @update:value="(next) => emit('visit', { calendar: next })"
            >
                <Segment v-for="name in CALENDAR_VIEWS" :key="name" :value="name" class="@max-xl/calendar:flex-1">
                    {{ t(`table.calendar.${name}`) }}
                </Segment>
            </Segmented>
        </div>
        <span :id="instructions" hidden>{{
            t(calendar.end ? 'table.calendar.instructions' : 'table.calendar.instructions_move')
        }}</span>
        <div
            ref="grid"
            role="group"
            :aria-label="title"
            :aria-busy="loading"
            :class="
                cn(
                    isOnCard ? 'border-t' : 'overflow-clip rounded-xl border bg-card',
                    held && 'cursor-grabbing',
                    loading && 'opacity-60 transition-opacity duration-100',
                )
            "
            @keydown.capture="grab"
            @focus.capture="onFocus"
            @blur.capture="onBlur"
        >
            <FullCalendar :key="`${view} ${date}`" :options="options">
                <template #dayHeaderContent="day">
                    {{ day.weekdayText
                    }}<DayNumber v-if="view !== 'month'" :is-today="day.isToday">{{ day.dayNumberText }}</DayNumber>
                </template>
                <template #dayCellTopContent="day">
                    <MarkedDay
                        v-if="marksDays"
                        :number="day.dayNumberText"
                        :is-today="day.isToday"
                        :count="rowsOn(day.date).length"
                        :color="color"
                    />
                    <DayNumber v-else :is-today="day.isToday">{{ day.dayNumberText }}</DayNumber>
                </template>
                <template #listDayHeaderContent="day">
                    <template v-if="day.level === 0">
                        <span
                            class="row-span-2 self-center text-2xl font-semibold text-foreground tabular-nums @max-2xl/calendar:row-span-1"
                            >{{ day.dayNumberText }}</span
                        >
                        <span class="order-last inline-block first-letter:uppercase">{{ day.weekdayText }}</span>
                    </template>
                    <span v-else>{{ day.text }}</span>
                </template>
            </FullCalendar>
        </div>
        <p v-if="total > records.data.length" role="status" class="text-sm text-muted-foreground">
            {{ t('table.calendar.capped', { shown: records.data.length, total }) }}
        </p>
    </div>
</template>
