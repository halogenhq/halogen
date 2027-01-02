<script lang="ts">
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
    import { router } from '@inertiajs/svelte';
    import ChevronLeftIcon from '@lucide/svelte/icons/chevron-left';
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import { announce } from '@ui-sdk/core';
    import { firstDayOfWeek } from '@ui-sdk/core/date';
    import type {
        CalendarOptions,
        DayCellInfo,
        DayHeaderInfo,
        EventDisplayInfo,
        EventInput,
        ListDayHeaderInnerInfo,
    } from 'fullcalendar';
    import { Button } from '@/components/patterns/button';
    import { Segment, Segmented } from '@/components/patterns/segmented';
    import { useRows } from '@/components/table/data-table-cells';
    import { useIsOnCard } from '@/components/table/list-frame';
    import { ButtonGroup } from '@/components/ui/button-group';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { useLocale } from '@/lib/panel-context.svelte';
    import { useKept } from '@/lib/use-kept.svelte';
    import { useRecordWrite } from '@/lib/use-record-write.svelte';
    import { plugins } from './data-table-calendar/plugins';
    import DayNumber from './data-table-calendar/day-number.svelte';
    import FullCalendar from './data-table-calendar/full-calendar.svelte';
    import MarkedDay from './data-table-calendar/marked-day.svelte';
    import { useMonthRoom } from './data-table-calendar/use-month-room.svelte';

    const NO_EVENTS: EventInput[] = [];

    // A list's records on the days that they take, which the user moves, resizes and opens, and where they select a time for
    // a new one. The days come with the records, so the calendar draws again for each period.
    let {
        resource,
        base,
        panelPath,
        calendar,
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
        onVisit: (changes: ListParams) => void;
        onPreview: (key: string) => void;
    } = $props();

    const t = useTranslator();
    const place = useLocale();
    const locale = $derived(place.current.formattingLocale);
    const { edit } = useRows();
    const write = useRecordWrite(() => resource);
    const instructions = $props.id();
    const isOnCard = useIsOnCard();
    let frame = $state<HTMLElement | null>(null);
    const room = useMonthRoom(() => frame);
    const view = $derived(query.calendar ?? calendar.defaultView ?? (room.current.opensNarrow ? 'agenda' : 'month'));
    const color = $derived(calendar.color ?? 'primary');
    const isNarrow = $derived(room.current.isNarrow);
    const marksDays = $derived(view === 'month' && isNarrow);
    const date = $derived(query.date!);
    const timed = $derived(!calendar.withoutTime && (view === 'week' || view === 'day'));
    const zone = $derived(calendarZone(calendar, place.current.timeZone));
    const weekStart = $derived(firstDayOfWeek(locale));
    const states = $derived(new Map(rows.map((row) => [row.key, row])));

    let held = $state.raw<HeldRecord | null>(null);
    let days: { start: Date; end: Date } | null = null;
    let grid = $state<HTMLElement | null>(null);
    const events = new WeakMap<Element, string>();
    // The event that holds the focus, which the calendar draws anew as its record changes.
    let focused: string | null = null;

    const shows = $derived(calendarRows({ calendar, resource, base, panelPath, can, recordUrls, list, zone, edit }));
    // The calendar draws every event anew for another array.
    const kept = useKept(() => ({ events: shows.events(rows, held) }));
    const shown = $derived(kept.current.events);

    const rowsOn = (day: Date) => shows.rowsOn(rows, day);
    const wordsOf = (span: CalendarSpan) => spanWords(calendar, span, zone, locale);
    function save(change: ReturnType<typeof shows.writeTo>): boolean {
        if (change) write(change);
        return change !== null;
    }

    function release(message: 'drop' | 'cancel') {
        if (!held) return;
        const { key, from, to } = held;
        const row = states.get(key)!;
        const when = wordsOf(message === 'drop' ? to : from);
        announce(t(`table.calendar.${message}`, { label: shows.titleOf(row), when }));
        if (message === 'drop') save(shows.writeTo(row, to));
        held = null;
    }
    function grab(event: KeyboardEvent) {
        const element = (event.target as Element).closest('[data-event]');
        const row = states.get((element && events.get(element)) ?? '');
        const grabbed = held ? null : shows.grabbed(event, row);
        if (!row || !grabbed) return;
        held = grabbed;
        announce(t('table.calendar.grab', { label: shows.titleOf(row), when: wordsOf(grabbed.to) }));
    }
    function onHeldKey(event: KeyboardEvent) {
        const row = held && states.get(held.key);
        if (!row) return;
        const rtl = place.current.direction === 'rtl';
        const to = shows.heldKey(event, row, held!, { view, timed, rtl, days });
        if (to === null) return;
        if (to === 'drop' || to === 'cancel') return release(to);
        held = { ...held!, to };
        announce(t('table.calendar.move', { label: shows.titleOf(row), when: wordsOf(to) }));
    }
    const cancel = () => release('cancel');
    const isHolding = $derived(held !== null);
    // The calendar draws a record that moves to another day as another element, which leaves the keys to the document until
    // the new one takes the focus. After the key that grabs, which the document sees first otherwise.
    $effect(() => {
        if (!isHolding) return;
        const options = { capture: true };
        document.addEventListener('keydown', onHeldKey, options);
        document.addEventListener('pointerdown', cancel, options);
        return () => {
            document.removeEventListener('keydown', onHeldKey, options);
            document.removeEventListener('pointerdown', cancel, options);
        };
    });
    $effect(() => {
        void shown;
        void view;
        const key = focused;
        if (key === null || !grid) return;
        return refocusEvent(grid, (element) => events.get(element) === key);
    });
    const onFocus = ({ target }: FocusEvent) => {
        focused = events.get(target as Element) ?? null;
    };
    const onBlur = ({ relatedTarget }: FocusEvent) => {
        if (relatedTarget) focused = null;
    };

    const total = $derived('total' in records ? records.total : records.data.length);
    const title = $derived(periodTitle(view, date, weekStart, locale));

    const options = $derived<CalendarOptions>({
        ...calendarOptions(view, { timed, narrow: isNarrow, color }),
        plugins,
        initialDate: date,
        now: () => nativeText(new Date().toISOString(), {}, place.current.timeZone, 19),
        timeZone: zone,
        locale,
        direction: place.current.direction,
        firstDay: weekStart,
        moreLinkClick: (more) => {
            onVisit({ calendar: 'day', date: dayText(more.date, zone) });
            return 'none';
        },
        moreLinkText: (count) => t('table.calendar.more', { count }),
        noEventsText: t('table.calendar.empty'),
        allDayText: t('table.calendar.all_day'),
        events: marksDays ? NO_EVENTS : shown,
        navLinks: marksDays,
        navLinkHint: (text, day) => {
            const titles = rowsOn(day).map(shows.titleOf);
            return titles.length > 0 ? t('table.calendar.show_day', { date: text, titles: titles.join(', ') }) : text;
        },
        navLinkDayClick: (day) => {
            // The day's first record takes the focus, and the scroll, in the agenda.
            focused = rowsOn(day)[0]?.key ?? null;
            onVisit({ calendar: 'agenda', date: dayText(day, zone) });
        },
        datesSet: ({ start, end }) => {
            days = { start, end };
        },
        viewDidMount: ({ el }) => {
            if (timed) focusableHours(el);
        },
        eventDidMount: ({ el, event, isMirror }) => {
            if (isMirror) return;
            const row = states.get(event.id);
            el.dataset.event = '';
            events.set(el, event.id);
            if (row && shows.canMove(row)) el.setAttribute('aria-describedby', instructions);
            if (row && el.tabIndex === 0 && el.tagName !== 'A') el.setAttribute('role', 'button');
        },
        eventClick: ({ event, jsEvent }) => {
            const row = states.get(event.id);
            if (row) shows.open(row, jsEvent, onPreview);
        },
        eventDrop: ({ event, revert }) => {
            if (!save(shows.dropped(states.get(event.id)!, event))) revert();
        },
        eventResize: ({ event, revert }) => {
            if (!save(shows.resized(states.get(event.id)!, event))) revert();
        },
        selectable: createUrl !== null,
        select: (dates) => router.visit(slotUrl(createUrl!, calendar, selectedSlot(calendar, dates, zone), zone)),
    });
</script>

<!-- The list's band of a phone's selection stands right above. -->
<div class={cn('@container/calendar flex flex-col', isOnCard ? '[:not(.hidden)+&]:pt-3' : 'gap-3')} bind:this={frame}>
    <div class={cn('flex flex-wrap items-center gap-x-3 gap-y-2', isOnCard && 'px-4 pb-3')}>
        <p class="me-auto text-base font-medium first-letter:uppercase" aria-live="polite">{title}</p>
        <ButtonGroup>
            <Button
                variant="outline"
                size="icon"
                aria-label={t('table.calendar.previous')}
                onclick={() => onVisit({ date: steppedDate(view, date, -1) })}
            >
                <ChevronLeftIcon class="rtl:rotate-180" aria-hidden="true" />
            </Button>
            <Button variant="outline" onclick={() => onVisit({ date: undefined })}>{t('table.calendar.today')}</Button>
            <Button
                variant="outline"
                size="icon"
                aria-label={t('table.calendar.next')}
                onclick={() => onVisit({ date: steppedDate(view, date, 1) })}
            >
                <ChevronRightIcon class="rtl:rotate-180" aria-hidden="true" />
            </Button>
        </ButtonGroup>
        <Segmented
            class="@max-xl/calendar:w-full"
            aria-label={t('table.calendar.view')}
            bind:value={() => view, (next) => onVisit({ calendar: next })}
        >
            {#each CALENDAR_VIEWS as name (name)}
                <Segment class="@max-xl/calendar:flex-1" value={name}>{t(`table.calendar.${name}`)}</Segment>
            {/each}
        </Segmented>
    </div>
    <span id={instructions} hidden>
        {t(calendar.end ? 'table.calendar.instructions' : 'table.calendar.instructions_move')}
    </span>
    <div
        class={cn(
            isOnCard ? 'border-t' : 'overflow-clip rounded-xl border bg-card',
            held && 'cursor-grabbing',
            loading && 'opacity-60 transition-opacity duration-100',
        )}
        bind:this={grid}
        role="group"
        aria-label={title}
        aria-busy={loading}
        onkeydowncapture={grab}
        onfocuscapture={onFocus}
        onblurcapture={onBlur}
    >
        <!-- The calendar takes its view and its first day once. -->
        {#key `${view} ${date}`}
            <FullCalendar {options}>
                {#snippet dayHeaderContent(day: DayHeaderInfo)}
                    {day.weekdayText}{#if view !== 'month'}
                        <DayNumber isToday={day.isToday}>{day.dayNumberText}</DayNumber>
                    {/if}
                {/snippet}
                {#snippet dayCellTopContent(day: DayCellInfo)}
                    {#if marksDays}
                        <MarkedDay
                            number={day.dayNumberText}
                            isToday={day.isToday}
                            colors={shows.dotColors(rowsOn(day.date))}
                        />
                    {:else}
                        <DayNumber isToday={day.isToday}>{day.dayNumberText}</DayNumber>
                    {/if}
                {/snippet}
                {#snippet listDayHeaderContent(day: ListDayHeaderInnerInfo)}
                    {#if day.level === 0}
                        <span
                            class="row-span-2 self-center text-2xl font-semibold text-foreground tabular-nums @max-2xl/calendar:row-span-1"
                        >
                            {day.dayNumberText}
                        </span>
                        <span class="order-last inline-block first-letter:uppercase">{day.weekdayText}</span>
                    {:else}
                        <span>{day.text}</span>
                    {/if}
                {/snippet}
                {#snippet eventContent({ event, timeText, timeClass, titleClass }: EventDisplayInfo)}
                    {#if timeText}<bdi class={timeClass}>{timeText}</bdi>{/if}
                    <bdi class={titleClass}>{event.title || '\u00a0'}</bdi>
                {/snippet}
            </FullCalendar>
        {/key}
    </div>
    {#if total > records.data.length}
        <p class="text-sm text-muted-foreground" role="status">
            {t('table.calendar.capped', { shown: records.data.length, total })}
        </p>
    {/if}
</div>
