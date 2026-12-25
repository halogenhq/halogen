<script lang="ts">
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
    import { router } from '@inertiajs/svelte';
    import ChevronLeftIcon from '@lucide/svelte/icons/chevron-left';
    import ChevronRightIcon from '@lucide/svelte/icons/chevron-right';
    import { announce } from '@ui-sdk/core';
    import { firstDayOfWeek } from '@ui-sdk/core/date';
    import type { CalendarOptions, DayCellInfo, DayHeaderInfo, EventInput, ListDayHeaderInnerInfo } from 'fullcalendar';
    import { Button } from '@/components/patterns/button';
    import { Segment, Segmented } from '@/components/patterns/segmented';
    import { useRows, type RowState } from '@/components/table/data-table-cells';
    import { useIsOnCard } from '@/components/table/list-frame';
    import { ButtonGroup } from '@/components/ui/button-group';
    import { cn } from '@/lib/cn';
    import { useTranslator } from '@/lib/i18n';
    import { useLocale } from '@/lib/panel-context.svelte';
    import { useKept } from '@/lib/use-kept.svelte';
    import { useRecordWrite } from '@/lib/use-record-write.svelte';
    import { appearance, DAY_GRIDS, FC_VIEWS, plugins, sizes } from './data-table-calendar/appearance';
    import DayNumber from './data-table-calendar/day-number.svelte';
    import FullCalendar from './data-table-calendar/full-calendar.svelte';
    import MarkedDay from './data-table-calendar/marked-day.svelte';
    import { useMonthRoom } from './data-table-calendar/use-month-room.svelte';

    // A record that the user moves with the keyboard, from where it was to where it is.
    type Held = { key: string; from: CalendarSpan; to: CalendarSpan };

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
    const view = $derived(query.calendar ?? calendar.defaultView ?? (room.opensNarrow ? 'agenda' : 'month'));
    const color = $derived(calendar.color ?? 'primary');
    const isNarrow = $derived(room.isNarrow);
    const marksDays = $derived(view === 'month' && isNarrow);
    const date = $derived(query.date!);
    const timed = $derived(!calendar.withoutTime && (view === 'week' || view === 'day'));
    const zone = $derived(calendarZone(calendar, place.current.timeZone));
    const weekStart = $derived(firstDayOfWeek(locale));
    const states = $derived(new Map(rows.map((row) => [row.key, row])));

    let held = $state.raw<Held | null>(null);
    let days: { start: Date; end: Date } | null = null;
    let grid = $state<HTMLElement | null>(null);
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
    const page = $derived({ ...resource, table: { ...resource.table, recordClick: undefined } });
    const targetOf = (row: RowState) =>
        previews(row)
            ? null
            : rowTarget({ resource: page, record: row.record, base, panelPath, recordUrls, can, list });

    // The calendar draws every event anew for another array.
    const kept = useKept(() => ({
        events: rows.flatMap((row): EventInput[] => {
            const span = held?.key === row.key ? held.to : spanOf(calendar, row.record);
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
    const shown = $derived(kept.current.events);

    const rowsOn = (day: Date) =>
        rows.filter((row) => {
            const span = spanOf(calendar, row.record);
            return !!span && takesDay(calendar, span, dayText(day, zone), zone);
        });
    const wordsOf = (span: CalendarSpan) => spanWords(calendar, span, zone, locale);

    function save(key: string, to: CalendarSpan): boolean {
        const row = states.get(key);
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
        const row = states.get(key);
        if (!row) return;
        if (previews(row)) return onPreview(key);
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
        if (!held) return;
        const { key, from, to } = held;
        announce(
            t(`table.calendar.${message}`, {
                label: titleOf(states.get(key)!),
                when: wordsOf(message === 'drop' ? to : from),
            }),
        );
        if (message === 'drop') save(key, to);
        held = null;
    }
    function grab(event: KeyboardEvent) {
        const element = (event.target as Element).closest('[data-event]');
        const row = states.get((element && events.get(element)) ?? '');
        const span = row && spanOf(calendar, row.record);
        if (held || event.key !== ' ' || !span || !canMove(row)) return;
        event.preventDefault();
        held = { key: row.key, from: span, to: span };
        announce(t('table.calendar.grab', { label: titleOf(row), when: wordsOf(span) }));
    }
    function onHeldKey(event: KeyboardEvent) {
        const row = held && states.get(held.key);
        if (!row || event.altKey || event.ctrlKey || event.metaKey || event.key === 'Shift') return;
        if (event.key === 'Tab') return release('cancel');
        event.preventDefault();
        event.stopPropagation();
        if (event.key === ' ' || event.key === 'Enter') return release('drop');
        if (event.key === 'Escape') return release('cancel');
        const step = keyStep(event.key, view, timed, place.current.direction === 'rtl');
        if (!step || (event.shiftKey && !canResize(row))) return;
        const to = event.shiftKey
            ? resizedSpan(calendar, held!.to, step, zone)
            : movedSpan(calendar, held!.to, step, zone);
        if (!to || (days && !startsWithin(to, days))) return;
        held = { ...held!, to };
        announce(t('table.calendar.move', { label: titleOf(row), when: wordsOf(to) }));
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
        if (key === null) return;
        // The calendar measures a new element before it shows it, so the focus waits for that.
        let next = 0;
        const refocus = (frames: number) => {
            if (document.activeElement !== document.body || frames === 0) return;
            const drawn = grid?.querySelectorAll<HTMLElement>('[data-event]') ?? [];
            [...drawn].find((element) => events.get(element) === key)?.focus();
            next = requestAnimationFrame(() => refocus(frames - 1));
        };
        next = requestAnimationFrame(() => refocus(10));
        return () => cancelAnimationFrame(next);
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
        ...appearance,
        ...sizes(view),
        blockEventClass: cn(
            'border text-foreground hover:brightness-97 dark:hover:brightness-110',
            colorClass(color, 'event'),
        ),
        plugins,
        headerToolbar: false,
        initialView: !timed && view !== 'agenda' ? DAY_GRIDS[view] : FC_VIEWS[view],
        initialDate: date,
        now: () => nativeText(new Date().toISOString(), {}, place.current.timeZone, 19),
        timeZone: zone,
        locale,
        direction: place.current.direction,
        firstDay: weekStart,
        height: timed ? '70svh' : 'auto',
        fixedWeekCount: false,
        dayMaxEvents: view === 'month' ? 3 : false,
        moreLinkClick: (more) => {
            onVisit({ calendar: 'day', date: dayText(more.date, zone) });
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
        events: marksDays ? NO_EVENTS : shown,
        dayHeaderFormat: { weekday: 'short', ...(view !== 'month' && { day: 'numeric' }) },
        eventTimeFormat: { hour: 'numeric', minute: '2-digit', meridiem: 'short' },
        dayHeaderAlign: view === 'month' && !isNarrow ? 'start' : 'center',
        navLinks: marksDays,
        navLinkHint: (text, day) => {
            const titles = rowsOn(day).map(titleOf);
            return titles.length > 0 ? t('table.calendar.show_day', { date: text, titles: titles.join(', ') }) : text;
        },
        navLinkDayClick: (day) => {
            // The day's first record takes the focus, and the scroll, in the agenda.
            focused = rowsOn(day)[0]?.key ?? null;
            onVisit({ calendar: 'agenda', date: dayText(day, zone) });
        },
        listDayFormat: { weekday: 'long', day: 'numeric' },
        listDayAltFormat: { month: 'short', year: 'numeric' },
        datesSet: ({ start, end }) => {
            days = { start, end };
        },
        viewDidMount: ({ el }) => {
            // Without an event to focus, the keyboard has nothing else to scroll the hours with.
            for (const hours of timed ? el.querySelectorAll<HTMLElement>('div') : []) {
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
            const row = states.get(event.id);
            el.dataset.event = '';
            events.set(el, event.id);
            if (row && canMove(row)) el.setAttribute('aria-describedby', instructions);
            if (row && el.tabIndex === 0 && el.tagName !== 'A') el.setAttribute('role', 'button');
        },
        eventClick: ({ event, jsEvent }) => open(event.id, jsEvent),
        eventDrop: ({ event, revert }) => {
            const to = placedSpan(calendar, event);
            const { end } = spanOf(calendar, states.get(event.id)!.record)!;
            if (!save(event.id, end === null ? { ...to, end } : to)) revert();
        },
        eventResize: ({ event, revert }) => {
            const { start } = spanOf(calendar, states.get(event.id)!.record)!;
            if (!save(event.id, { ...placedSpan(calendar, event), start })) revert();
        },
        selectable: createUrl !== null,
        selectMirror: true,
        select: ({ start, startStr, end, endStr, allDay }) => {
            const slot = allDay
                ? daysSlot(calendar, startStr.slice(0, 10), dayBefore(endStr.slice(0, 10)), zone)
                : { start: momentOf(calendar, start, startStr), end: momentOf(calendar, end, endStr) };
            router.visit(slotUrl(createUrl!, calendar, slot, zone));
        },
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
                            count={rowsOn(day.date).length}
                            {color}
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
            </FullCalendar>
        {/key}
    </div>
    {#if total > records.data.length}
        <p class="text-sm text-muted-foreground" role="status">
            {t('table.calendar.capped', { shown: records.data.length, total })}
        </p>
    {/if}
</div>
