<script setup lang="ts">
import FullCalendar, { type CalendarOptions, type EventInput } from '@fullcalendar/vue3';
import type { Calendar, RecordAbilities, Records, RecordUrls, Resource, TableQuery } from '@halogenhq/core';
import {
    CALENDAR_VIEWS,
    calendarOptions,
    calendarRows,
    calendarZone,
    dayText,
    focusableHours,
    periodTitle,
    refocusEvent,
    selectedSlot,
    slotUrl,
    spanWords,
    steppedDate,
    type CalendarSpan,
    type HeldRecord,
} from '@halogenhq/core/calendar';
import { nativeText } from '@halogenhq/core/date-time';
import type { ListParams, RowState } from '@halogenhq/core/table';
import { router } from '@inertiajs/vue3';
import { ChevronLeftIcon, ChevronRightIcon } from '@lucide/vue';
import { announce } from '@ui-sdk/core';
import { firstDayOfWeek } from '@ui-sdk/core/date';
import { computed, shallowRef, useId, useTemplateRef, watch, watchPostEffect } from 'vue';
import { Button } from '@/components/patterns/button';
import { Segment, Segmented } from '@/components/patterns/segmented';
import { useRows } from '@/components/table/data-table-cells';
import { useIsOnCard } from '@/components/table/list-frame';
import { ButtonGroup } from '@/components/ui/button-group';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useLocale } from '@/lib/panel-context';
import { useKept } from '@/lib/use-kept';
import { useRecordWrite } from '@/lib/use-record-write';
import { plugins } from './plugins';
import DayNumber from './day-number.vue';
import MarkedDay from './marked-day.vue';
import { useMonthRoom } from './use-month-room';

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

const held = shallowRef<HeldRecord | null>(null);
let days: { start: Date; end: Date } | null = null;
const grid = useTemplateRef<HTMLElement>('grid');
const events = new WeakMap<Element, string>();
// The event that holds the focus, which the calendar draws anew as its record changes.
let focused: string | null = null;

const shows = computed(() =>
    calendarRows({ calendar, resource, base, panelPath, can, recordUrls, list, zone: zone.value, edit }),
);
// The calendar draws every event anew for another array, which `keepSame` keeps as a record's value alone.
const kept = useKept(() => ({ events: shows.value.events(rows, held.value) }));
const shown = computed(() => kept.value.events);

const rowsOn = (day: Date) => shows.value.rowsOn(rows, day);
const wordsOf = (span: CalendarSpan) => spanWords(calendar, span, zone.value, locale.value);
function save(change: ReturnType<typeof shows.value.writeTo>): boolean {
    if (change) write(change);
    return change !== null;
}

function release(message: 'drop' | 'cancel') {
    if (!held.value) return;
    const { key, from, to } = held.value;
    const row = states.value.get(key)!;
    const when = wordsOf(message === 'drop' ? to : from);
    announce(t(`table.calendar.${message}`, { label: shows.value.titleOf(row), when }));
    if (message === 'drop') save(shows.value.writeTo(row, to));
    held.value = null;
}
function grab(event: KeyboardEvent) {
    const element = (event.target as Element).closest('[data-event]');
    const row = states.value.get((element && events.get(element)) ?? '');
    const grabbed = held.value ? null : shows.value.grabbed(event, row);
    if (!row || !grabbed) return;
    held.value = grabbed;
    announce(t('table.calendar.grab', { label: shows.value.titleOf(row), when: wordsOf(grabbed.to) }));
}
function onHeldKey(event: KeyboardEvent) {
    const row = held.value && states.value.get(held.value.key);
    if (!row) return;
    const rtl = place.value.direction === 'rtl';
    const to = shows.value.heldKey(event, row, held.value!, { view: view.value, timed: timed.value, rtl, days });
    if (to === null) return;
    if (to === 'drop' || to === 'cancel') return release(to);
    held.value = { ...held.value!, to };
    announce(t('table.calendar.move', { label: shows.value.titleOf(row), when: wordsOf(to) }));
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
        if (key === null || !grid.value) return;
        onCleanup(refocusEvent(grid.value, (element) => events.get(element) === key));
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
    ...calendarOptions(view.value, { timed: timed.value, narrow: isNarrow.value, color: color.value }),
    plugins,
    initialDate: date.value,
    now: () => nativeText(new Date().toISOString(), {}, place.value.timeZone, 19),
    timeZone: zone.value,
    locale: locale.value,
    direction: place.value.direction,
    firstDay: weekStart.value,
    moreLinkClick: (more) => {
        emit('visit', { calendar: 'day', date: dayText(more.date, zone.value) });
        return 'none';
    },
    moreLinkText: (count) => t('table.calendar.more', { count }),
    noEventsText: t('table.calendar.empty'),
    allDayText: t('table.calendar.all_day'),
    events: marksDays.value ? NO_EVENTS : shown.value,
    navLinks: marksDays.value,
    navLinkHint: (text, day) => {
        const titles = rowsOn(day).map(shows.value.titleOf);
        return titles.length > 0 ? t('table.calendar.show_day', { date: text, titles: titles.join(', ') }) : text;
    },
    navLinkDayClick: (day) => {
        // The day's first record takes the focus, and the scroll, in the agenda.
        focused = rowsOn(day)[0]?.key ?? null;
        emit('visit', { calendar: 'agenda', date: dayText(day, zone.value) });
    },
    datesSet: ({ start, end }) => {
        days = { start, end };
    },
    viewDidMount: ({ el }) => {
        if (timed.value) focusableHours(el);
    },
    eventDidMount: ({ el, event, isMirror }) => {
        if (isMirror) return;
        const row = states.value.get(event.id);
        el.dataset.event = '';
        events.set(el, event.id);
        if (row && shows.value.canMove(row)) el.setAttribute('aria-describedby', instructions);
        if (row && el.tabIndex === 0 && el.tagName !== 'A') el.setAttribute('role', 'button');
    },
    eventClick: ({ event, jsEvent }) => {
        const row = states.value.get(event.id);
        if (row) shows.value.open(row, jsEvent, (key) => emit('preview', key));
    },
    eventDrop: ({ event, revert }) => {
        if (!save(shows.value.dropped(states.value.get(event.id)!, event))) revert();
    },
    eventResize: ({ event, revert }) => {
        if (!save(shows.value.resized(states.value.get(event.id)!, event))) revert();
    },
    selectable: createUrl !== null,
    select: (dates) =>
        router.visit(slotUrl(createUrl!, calendar, selectedSlot(calendar, dates, zone.value), zone.value)),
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
                        :colors="shows.dotColors(rowsOn(day.date))"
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
                <template #eventContent="{ event, timeText, timeClass, titleClass }">
                    <bdi v-if="timeText" :class="timeClass">{{ timeText }}</bdi>{{ ' '
                    }}<bdi :class="titleClass">{{ event.title || '\u00a0' }}</bdi>
                </template>
            </FullCalendar>
        </div>
        <p v-if="total > records.data.length" role="status" class="text-sm text-muted-foreground">
            {{ t('table.calendar.capped', { shown: records.data.length, total }) }}
        </p>
    </div>
</template>
