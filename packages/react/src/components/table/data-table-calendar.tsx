import {
    colorClass,
    isPanelUrl,
    recordTitle,
    type Calendar,
    type CalendarView,
    type Color,
    type RecordAbilities,
    type Records,
    type RecordUrls,
    type Resource,
    type TableQuery,
} from '@halogenhq/core';
import {
    CALENDAR_VIEWS,
    dayAfter,
    dayBefore,
    daysSlot,
    movedSpan,
    periodTitle,
    resizedSpan,
    slotUrl,
    spanOf,
    spanWrite,
    steppedDate,
    withSpan,
    type CalendarSpan,
    type CalendarStep,
} from '@halogenhq/core/calendar';
import { nativeText } from '@halogenhq/core/date-time';
import { rowTarget, type ListParams } from '@halogenhq/core/table';
import FullCalendar, { type CalendarOptions, type EventApi, type EventInput } from '@fullcalendar/react';
import dayGrid from '@fullcalendar/react/daygrid';
import interaction from '@fullcalendar/react/interaction';
import list from '@fullcalendar/react/list';
import timeGrid from '@fullcalendar/react/timegrid';
import '@fullcalendar/react/skeleton.css';
import { router } from '@inertiajs/react';
import { announce } from '@ui-sdk/core';
import { firstDayOfWeek } from '@ui-sdk/core/date';
import { ChevronLeftIcon, ChevronRightIcon } from 'lucide-react';
import {
    use,
    useEffect,
    useEffectEvent,
    useId,
    useLayoutEffect,
    useMemo,
    useRef,
    useState,
    type FocusEvent,
    type KeyboardEvent,
    type ReactNode,
    type RefObject,
} from 'react';
import { Segment, Segmented } from '@/components/patterns/segmented';
import { RowsContext, type RowState } from '@/components/table/data-table-cells';
import { ListCardContext } from '@/components/table/list-frame';
import { Button } from '@/components/patterns/button';
import { ButtonGroup } from '@/components/ui/button-group';
import { useKept } from '@/hooks/use-kept';
import { useRecordWrite } from '@/hooks/use-record-write';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';
import { useLocale } from '@/lib/panel-context';

type Props = {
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
};

// A record that the user moves with the keyboard, from where it was to where it is.
type Held = { key: string; from: CalendarSpan; to: CalendarSpan };

type Days = { start: Date; end: Date };

const plugins = [dayGrid, timeGrid, list, interaction];

const FC_VIEWS: Record<CalendarView, string> = {
    month: 'dayGridMonth',
    week: 'timeGridWeek',
    day: 'timeGridDay',
    agenda: 'listMonth',
};

const SNAP_MINUTES = 15;

const line = 'border border-border';

// The grid's look, on the panel's tokens over the calendar's structural stylesheet.
const appearance: CalendarOptions = {
    className: 'text-sm',
    tableHeaderClass: 'bg-muted dark:bg-muted/50',
    dayHeaderClass: 'border border-transparent',
    dayHeaderInnerClass: ({ isNarrow }) =>
        cn(
            'flex items-center font-medium text-muted-foreground tabular-nums',
            isNarrow ? 'flex-col px-0.5 py-1.5' : 'gap-1.5 px-3 py-2',
        ),
    dayHeaderDividerClass: 'border-b border-border',
    dayRowClass: line,
    dayCellClass: ({ isOther }) => cn(line, isOther && 'bg-muted/50'),
    dayLaneClass: line,
    dayLaneInnerClass: 'mx-0.5',
    slotLaneClass: ({ isMinor }) => cn(line, isMinor && 'border-dotted'),
    slotHeaderClass: 'justify-end border border-transparent',
    slotHeaderInnerClass: ({ isFirst }) =>
        cn('relative -top-2 px-2 text-end text-xs text-muted-foreground tabular-nums', isFirst && 'invisible'),
    slotHeaderDividerClass: 'border-e border-border',
    fillerClass: 'border border-transparent',
    eventClass: ({ isDragging, isInteractive }) =>
        cn(
            'rounded-md outline-offset-1 focus-visible:outline-2 focus-visible:outline-ring',
            isInteractive && 'cursor-pointer',
            isDragging && 'shadow-lg',
        ),
    blockEventInnerClass: 'text-xs',
    rowEventClass: 'mx-0.5 mb-1 border-s-3 @5xl/calendar:mx-1',
    rowEventInnerClass: 'flex min-w-0 flex-col py-1 ps-1 @5xl/calendar:px-2',
    rowEventTimeClass: 'tabular-nums',
    rowEventTitleClass: 'min-w-0 font-medium wrap-break-word whitespace-normal',
    columnEventClass: 'border-s-3 ring ring-card',
    columnEventInnerClass: ({ isShort }) =>
        cn('flex px-1.5 py-0.5', isShort ? 'flex-row items-center gap-1' : 'flex-col'),
    columnEventTimeClass: 'overflow-hidden whitespace-nowrap tabular-nums opacity-80',
    columnEventTitleClass: 'min-w-0 overflow-hidden font-medium',
    columnEventAfterClass: ({ isEndResizable }) =>
        isEndResizable ? 'inset-x-0 bottom-0 h-1.5 cursor-ns-resize' : undefined,
    rowEventAfterClass: ({ isEndResizable }) => (isEndResizable ? 'inset-y-0 end-0 w-1.5 cursor-ew-resize' : undefined),
    listDayClass: 'flex border-b border-border last:border-b-0',
    listDayHeaderClass:
        'grid w-28 shrink-0 content-center px-4 py-3 text-xs text-muted-foreground @2xl/calendar:w-52 @2xl/calendar:grid-cols-[auto_1fr] @2xl/calendar:gap-x-3',
    listDayHeaderInnerClass: 'contents',
    listDayBodyClass: 'flex min-w-0 flex-1 flex-col justify-center py-1',
    listItemEventClass: 'px-4 py-2 hover:bg-accent',
    listItemEventInnerClass:
        'flex min-w-0 flex-col gap-x-6 gap-y-0.5 text-sm @2xl/calendar:flex-row @2xl/calendar:items-baseline',
    listItemEventTimeClass: 'order-first w-40 shrink-0 text-muted-foreground tabular-nums',
    listItemEventTitleClass: 'min-w-0 font-medium',
    noEventsClass: 'flex min-h-48 items-center justify-center text-muted-foreground',
    rowMoreLinkClass: 'mx-0.5 rounded-md focus-visible:outline-2 focus-visible:outline-ring',
    rowMoreLinkInnerClass: 'px-1.5 py-0.5 text-xs text-muted-foreground hover:text-foreground max-sm:px-0.5',
    highlightClass: 'bg-primary/10',
    nowIndicatorLineClass: 'border-t border-destructive',
    dayCellTopInnerClass: ({ hasNavLink, isOther }) =>
        cn(
            hasNavLink
                ? 'flex h-16 cursor-pointer flex-col items-center gap-1 pt-1 -outline-offset-2 focus-visible:outline-2 focus-visible:outline-ring'
                : 'm-1 inline-flex',
            isOther && 'text-muted-foreground',
        ),
};

// A list's records on the days that they take, which the user moves, resizes and opens, and where they select a time
// for a new one. The days come with the records, so the calendar draws again for each period.
export function DataTableCalendar({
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
}: Props) {
    const t = useTranslator();
    const { formattingLocale: locale, timeZone, direction } = useLocale();
    const { edit } = use(RowsContext)!;
    const write = useRecordWrite(resource);
    const instructions = useId();
    const frame = useRef<HTMLDivElement>(null);
    const isOnCard = use(ListCardContext);
    const { opensNarrow, isNarrow } = useMonthRoom(frame);
    const view = query.calendar ?? calendar.defaultView ?? (opensNarrow ? 'agenda' : 'month');
    const color = calendar.color ?? 'primary';
    const marksDays = view === 'month' && isNarrow;
    const date = query.date!;
    const timed = !calendar.withoutTime && (view === 'week' || view === 'day');
    // A date and a wall time read the same in every zone.
    const zone = calendar.withoutTime || calendar.withoutTimezone ? 'UTC' : timeZone;
    const weekStart = firstDayOfWeek(locale);
    const states = new Map(rows.map((row) => [row.key, row]));

    const [held, setHeld] = useState<Held | null>(null);
    const days = useRef<Days | null>(null);
    const grid = useRef<HTMLDivElement>(null);
    const events = useRef(new WeakMap<Element, string>());
    // The event that holds the focus, which the calendar draws anew as its record changes.
    const focused = useRef<string | null>(null);

    const canWrite = (row: RowState, column: string | undefined) => !!column && edit(row, column) !== null;
    const canMove = (row: RowState) => {
        const { end } = spanOf(calendar, row.record) ?? { end: null };
        return !calendar.withoutMoves && canWrite(row, calendar.start) && (end === null || canWrite(row, calendar.end));
    };
    const canResize = (row: RowState) => !calendar.withoutMoves && canWrite(row, calendar.end);
    const titleOf = ({ record }: RowState) =>
        calendar.title ? String(record[calendar.title] ?? '') : recordTitle(resource, record);
    const previews = (row: RowState) => resource.table.recordClick === 'preview' && row.clicks;
    const page = useMemo(() => ({ ...resource, table: { ...resource.table, recordClick: undefined } }), [resource]);
    const targetOf = (row: RowState) =>
        previews(row)
            ? null
            : rowTarget({ resource: page, record: row.record, base, panelPath, recordUrls, can, list });

    // The calendar draws every event anew for another array.
    const { events: shown } = useKept({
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
    });

    const at = (value: string) => new Date(calendar.withoutTimezone ? `${value.slice(0, 19)}Z` : value);
    const dayIn = (value: string) =>
        calendar.withoutTime ? value.slice(0, 10) : nativeText(at(value).toISOString(), {}, zone, 19).slice(0, 10);
    // The calendar hands a day over as its midnight in the zone.
    const dayText = (day: Date) => nativeText(day.toISOString(), {}, zone, 19).slice(0, 10);
    const rowsOn = (day: string) =>
        rows.filter((row) => {
            const span = spanOf(calendar, row.record);
            return !!span && dayIn(span.start) <= day && day <= dayIn(span.end ?? span.start);
        });

    const spanWords = ({ start, end }: CalendarSpan) => {
        const format = new Intl.DateTimeFormat(locale, {
            dateStyle: 'full',
            ...(!calendar.withoutTime && { timeStyle: 'short' }),
            timeZone: zone,
        });
        return end ? format.formatRange(at(start), at(end)) : format.format(at(start));
    };

    const save = (key: string, to: CalendarSpan): boolean => {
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
    };

    const wireOf = (at: Date, text: string) => {
        if (calendar.withoutTime) return text.slice(0, 10);
        return calendar.withoutTimezone ? text.slice(0, 19) : at.toISOString();
    };
    const placed = (event: EventApi): CalendarSpan => {
        const end = event.end && wireOf(event.end, event.endStr);
        return {
            start: wireOf(event.start!, event.startStr),
            end: end && calendar.withoutTime ? dayBefore(end) : end,
        };
    };

    const open = (key: string, click: MouseEvent | null) => {
        const row = states.get(key);
        if (!row) return;
        if (previews(row)) return onPreview(key);
        const target = targetOf(row);
        const newTab = click?.metaKey || click?.ctrlKey || click?.shiftKey;
        if (!target || newTab || !isPanelUrl(target.url, panelPath)) return;
        click?.preventDefault();
        router.visit(
            target.url,
            target.only ? { only: target.only, preserveState: true, preserveScroll: true } : undefined,
        );
    };

    const release = (message: 'drop' | 'cancel') => {
        if (!held) return;
        const span = message === 'drop' ? held.to : held.from;
        announce(t(`table.calendar.${message}`, { label: titleOf(states.get(held.key)!), when: spanWords(span) }));
        if (message === 'drop') save(held.key, held.to);
        setHeld(null);
    };
    const onGrab = (event: KeyboardEvent<HTMLElement>) => {
        const element = (event.target as Element).closest('[data-event]');
        const row = states.get((element && events.current.get(element)) ?? '');
        const span = row && spanOf(calendar, row.record);
        if (held || event.key !== ' ' || !span || !canMove(row)) return;
        event.preventDefault();
        setHeld({ key: row.key, from: span, to: span });
        announce(t('table.calendar.grab', { label: titleOf(row), when: spanWords(span) }));
    };
    const onHeldKey = useEffectEvent((event: globalThis.KeyboardEvent) => {
        const row = held && states.get(held.key);
        if (!row || event.altKey || event.ctrlKey || event.metaKey || event.key === 'Shift') return;
        if (event.key === 'Tab') return release('cancel');
        event.preventDefault();
        event.stopPropagation();
        if (event.key === ' ' || event.key === 'Enter') return release('drop');
        if (event.key === 'Escape') return release('cancel');
        const step = stepOf(event.key, view, timed, direction === 'rtl');
        if (!step || (event.shiftKey && !canResize(row))) return;
        const to = event.shiftKey
            ? resizedSpan(calendar, held.to, step, zone)
            : movedSpan(calendar, held.to, step, zone);
        if (!to || !isWithin(to, days.current)) return;
        setHeld({ ...held, to });
        announce(t('table.calendar.move', { label: titleOf(row), when: spanWords(to) }));
    });
    const cancel = useEffectEvent(() => release('cancel'));
    const isHolding = held !== null;
    // The calendar draws a record that moves to another day as another element, which leaves the keys to the document
    // until the new one takes the focus.
    useEffect(() => {
        if (!isHolding) return;
        const options = { capture: true };
        document.addEventListener('keydown', onHeldKey, options);
        document.addEventListener('pointerdown', cancel, options);
        return () => {
            document.removeEventListener('keydown', onHeldKey, options);
            document.removeEventListener('pointerdown', cancel, options);
        };
    }, [isHolding]);
    useEffect(() => {
        const key = focused.current;
        if (key === null) return;
        // The calendar measures a new element before it shows it, so the focus waits for that.
        let frame = 0;
        const refocus = (frames: number) => {
            if (document.activeElement !== document.body || frames === 0) return;
            const drawn = grid.current?.querySelectorAll<HTMLElement>('[data-event]') ?? [];
            [...drawn].find((element) => events.current.get(element) === key)?.focus();
            frame = requestAnimationFrame(() => refocus(frames - 1));
        };
        frame = requestAnimationFrame(() => refocus(10));
        return () => cancelAnimationFrame(frame);
    }, [shown, view]);
    const onFocus = ({ target }: FocusEvent) => {
        focused.current = events.current.get(target) ?? null;
    };
    const onBlur = ({ relatedTarget }: FocusEvent) => {
        if (relatedTarget) focused.current = null;
    };

    const total = 'total' in records ? records.total : records.data.length;
    const title = periodTitle(view, date, weekStart, locale);
    return (
        <div
            ref={frame}
            className={cn(
                '@container/calendar flex flex-col',
                // The list's band of a phone's selection stands right above.
                isOnCard ? '[:not(.hidden)+&]:pt-3' : 'gap-3',
            )}
        >
            <div className={cn('flex flex-wrap items-center gap-x-3 gap-y-2', isOnCard && 'px-4 pb-3')}>
                <p aria-live="polite" className="me-auto text-base font-medium first-letter:uppercase">
                    {title}
                </p>
                <ButtonGroup>
                    <Button
                        variant="outline"
                        size="icon"
                        aria-label={t('table.calendar.previous')}
                        onClick={() => onVisit({ date: steppedDate(view, date, -1) })}
                    >
                        <ChevronLeftIcon aria-hidden="true" className="rtl:rotate-180" />
                    </Button>
                    <Button variant="outline" onClick={() => onVisit({ date: undefined })}>
                        {t('table.calendar.today')}
                    </Button>
                    <Button
                        variant="outline"
                        size="icon"
                        aria-label={t('table.calendar.next')}
                        onClick={() => onVisit({ date: steppedDate(view, date, 1) })}
                    >
                        <ChevronRightIcon aria-hidden="true" className="rtl:rotate-180" />
                    </Button>
                </ButtonGroup>
                <Segmented
                    aria-label={t('table.calendar.view')}
                    className="@max-xl/calendar:w-full"
                    value={view}
                    onValueChange={(next) => onVisit({ calendar: next })}
                >
                    {CALENDAR_VIEWS.map((name) => (
                        <Segment key={name} value={name} className="@max-xl/calendar:flex-1">
                            {t(`table.calendar.${name}`)}
                        </Segment>
                    ))}
                </Segmented>
            </div>
            <span id={instructions} hidden>
                {t(calendar.end ? 'table.calendar.instructions' : 'table.calendar.instructions_move')}
            </span>
            <div
                ref={grid}
                role="group"
                aria-label={title}
                aria-busy={loading}
                className={cn(
                    isOnCard ? 'border-t' : 'overflow-clip rounded-xl border bg-card',
                    held && 'cursor-grabbing',
                    loading && 'opacity-60 transition-opacity duration-100',
                )}
                onKeyDownCapture={onGrab}
                onFocusCapture={onFocus}
                onBlurCapture={onBlur}
            >
                <FullCalendar
                    key={`${view} ${date}`}
                    {...appearance}
                    blockEventClass={cn(
                        'border text-foreground hover:brightness-97 dark:hover:brightness-110',
                        colorClass(color, 'event'),
                    )}
                    plugins={plugins}
                    headerToolbar={false}
                    initialView={!timed && view !== 'agenda' ? DAY_GRIDS[view] : FC_VIEWS[view]}
                    initialDate={date}
                    now={() => nativeText(new Date().toISOString(), {}, timeZone, 19)}
                    timeZone={zone}
                    locale={locale}
                    direction={direction}
                    firstDay={weekStart}
                    height={timed ? '70svh' : 'auto'}
                    fixedWeekCount={false}
                    dayMaxEvents={view === 'month' ? 3 : false}
                    moreLinkClick={({ date }) => {
                        onVisit({ calendar: 'day', date: dayText(date) });
                        return 'none';
                    }}
                    moreLinkText={(count) => t('table.calendar.more', { count })}
                    allDaySlot={false}
                    nowIndicator
                    scrollTime="08:00"
                    slotDuration="00:30"
                    snapDuration={{ minutes: SNAP_MINUTES }}
                    defaultTimedEventDuration="01:00"
                    forceEventDuration
                    eventDisplay="block"
                    noEventsText={t('table.calendar.empty')}
                    allDayText={t('table.calendar.all_day')}
                    events={marksDays ? NO_EVENTS : shown}
                    dayHeaderFormat={{ weekday: 'short', ...(view !== 'month' && { day: 'numeric' }) }}
                    eventTimeFormat={{ hour: 'numeric', minute: '2-digit', meridiem: 'short' }}
                    dayHeaderAlign={view === 'month' && !isNarrow ? 'start' : 'center'}
                    dayHeaderContent={(day) =>
                        view === 'month' ? (
                            day.weekdayText
                        ) : (
                            <>
                                {day.weekdayText}
                                <DayNumber isToday={day.isToday}>{day.dayNumberText}</DayNumber>
                            </>
                        )
                    }
                    dayCellTopContent={(day) =>
                        marksDays ? (
                            <MarkedDay
                                number={day.dayNumberText}
                                isToday={day.isToday}
                                count={rowsOn(dayText(day.date)).length}
                                color={color}
                            />
                        ) : (
                            <DayNumber isToday={day.isToday}>{day.dayNumberText}</DayNumber>
                        )
                    }
                    navLinks={marksDays}
                    navLinkHint={(text, day) => {
                        const titles = rowsOn(dayText(day)).map(titleOf);
                        return titles.length > 0
                            ? t('table.calendar.show_day', { date: text, titles: titles.join(', ') })
                            : text;
                    }}
                    navLinkDayClick={(day) => {
                        const on = dayText(day);
                        // The day's first record takes the focus, and the scroll, in the agenda.
                        focused.current = rowsOn(on)[0]?.key ?? null;
                        onVisit({ calendar: 'agenda', date: on });
                    }}
                    listDayFormat={{ weekday: 'long', day: 'numeric' }}
                    listDayAltFormat={{ month: 'short', year: 'numeric' }}
                    listDayHeaderContent={(day) =>
                        day.level === 0 ? (
                            <>
                                <span className="row-span-2 self-center text-2xl font-semibold text-foreground tabular-nums @max-2xl/calendar:row-span-1">
                                    {day.dayNumberText}
                                </span>
                                <span className="order-last inline-block first-letter:uppercase">
                                    {day.weekdayText}
                                </span>
                            </>
                        ) : (
                            <span>{day.text}</span>
                        )
                    }
                    datesSet={({ start, end }) => {
                        days.current = { start, end };
                    }}
                    viewDidMount={({ el }) => {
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
                    }}
                    eventDidMount={({ el, event, isMirror }) => {
                        if (isMirror) return;
                        const row = states.get(event.id);
                        el.dataset.event = '';
                        events.current.set(el, event.id);
                        if (row && canMove(row)) el.setAttribute('aria-describedby', instructions);
                        if (row && el.tabIndex === 0 && el.tagName !== 'A') el.setAttribute('role', 'button');
                    }}
                    eventClick={({ event, jsEvent }) => open(event.id, jsEvent)}
                    eventDrop={({ event, revert }) => {
                        const to = placed(event);
                        const { end } = spanOf(calendar, states.get(event.id)!.record)!;
                        if (!save(event.id, end === null ? { ...to, end } : to)) revert();
                    }}
                    eventResize={({ event, revert }) => {
                        const { start } = spanOf(calendar, states.get(event.id)!.record)!;
                        if (!save(event.id, { ...placed(event), start })) revert();
                    }}
                    selectable={createUrl !== null}
                    selectMirror
                    select={({ start, startStr, end, endStr, allDay }) => {
                        const slot = allDay
                            ? daysSlot(calendar, startStr.slice(0, 10), dayBefore(endStr.slice(0, 10)), zone)
                            : { start: wireOf(start, startStr), end: wireOf(end, endStr) };
                        router.visit(slotUrl(createUrl!, calendar, slot, zone));
                    }}
                />
            </div>
            {total > records.data.length && (
                <p role="status" className="text-sm text-muted-foreground">
                    {t('table.calendar.capped', { shown: records.data.length, total })}
                </p>
            )}
        </div>
    );
}

// In root ems: seven days share it, and a day of less than 5 has no room for a time and a title.
const MONTH_WIDTH = 40;

// Whether the calendar has no room for a month's events, and whether it opened so: it keeps its view as its room changes
// under the user.
function useMonthRoom(frame: RefObject<HTMLElement | null>) {
    const [room, setRoom] = useState({ opensNarrow: false, isNarrow: false });
    useLayoutEffect(() => {
        const element = frame.current;
        if (!element) return;
        const rem = Number.parseFloat(getComputedStyle(document.documentElement).fontSize) || 16;
        const measure = () => element.clientWidth > 0 && element.clientWidth < MONTH_WIDTH * rem;
        const opensNarrow = measure();
        const update = () => {
            const isNarrow = measure();
            setRoom((room) =>
                room.isNarrow === isNarrow && room.opensNarrow === opensNarrow ? room : { opensNarrow, isNarrow },
            );
        };
        update();
        const observer = new ResizeObserver(update);
        observer.observe(element);
        return () => observer.disconnect();
    }, [frame]);
    return room;
}

const NO_EVENTS: EventInput[] = [];

// The most dots that a day of a narrow month has the room for.
const DOTS = 3;

function DayNumber({ isToday, children }: { isToday: boolean; children: ReactNode }) {
    return (
        <span
            className={cn(
                'inline-flex h-6 min-w-6 items-center justify-center rounded-full px-1 text-sm tabular-nums',
                isToday && 'bg-primary font-medium text-primary-foreground',
            )}
        >
            {children}
        </span>
    );
}

// A day of a month that has no room for its records' titles, with a dot for each.
function MarkedDay({
    number,
    isToday,
    count,
    color,
}: {
    number: string;
    isToday: boolean;
    count: number;
    color: Color;
}) {
    return (
        <>
            <DayNumber isToday={isToday}>{number}</DayNumber>
            <span className="flex h-2 items-center gap-1">
                {Array.from({ length: Math.min(count, DOTS) }, (_, index) => (
                    <span key={index} data-dot="" className={cn('size-2 rounded-full', colorClass(color, 'mark'))} />
                ))}
            </span>
        </>
    );
}

const DAY_GRIDS = { month: 'dayGridMonth', week: 'dayGridWeek', day: 'dayGridDay' };

// How far an arrow key moves the held record: along the hours of a day in a grid of hours, else over the days.
function stepOf(key: string, view: CalendarView, timed: boolean, rtl: boolean): CalendarStep | null {
    const across = rtl ? -1 : 1;
    const down = timed ? { minutes: SNAP_MINUTES } : { days: view === 'month' ? 7 : 1 };
    switch (key) {
        case 'ArrowLeft':
            return { days: -across };
        case 'ArrowRight':
            return { days: across };
        case 'ArrowUp':
            return timed ? { minutes: -SNAP_MINUTES } : { days: -down.days! };
        case 'ArrowDown':
            return down;
        default:
            return null;
    }
}

// Whether the calendar shows the day that the record starts on.
function isWithin({ start }: CalendarSpan, days: Days | null): boolean {
    const at = Date.parse(start);
    return !days || (at >= days.start.getTime() && at < days.end.getTime());
}
