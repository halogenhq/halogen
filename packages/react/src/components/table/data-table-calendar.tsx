import {
    colorClass,
    type Calendar,
    type Color,
    type RecordAbilities,
    type Records,
    type RecordUrls,
    type Resource,
    type TableQuery,
} from '@halogenhq/core';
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
    watchMonthRoom,
    WIDE_MONTH,
    type CalendarSpan,
    type HeldRecord,
} from '@halogenhq/core/calendar';
import { nativeText } from '@halogenhq/core/date-time';
import type { ListParams, RowState } from '@halogenhq/core/table';
import FullCalendar, { type EventInput } from '@fullcalendar/react';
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
    useRef,
    useState,
    type FocusEvent,
    type KeyboardEvent,
    type ReactNode,
    type RefObject,
} from 'react';
import { Segment, Segmented } from '@/components/patterns/segmented';
import { RowsContext } from '@/components/table/data-table-cells';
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

type Days = { start: Date; end: Date };

const plugins = [dayGrid, timeGrid, list, interaction];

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
    const zone = calendarZone(calendar, timeZone);
    const weekStart = firstDayOfWeek(locale);
    const states = new Map(rows.map((row) => [row.key, row]));

    const [held, setHeld] = useState<HeldRecord | null>(null);
    const days = useRef<Days | null>(null);
    const grid = useRef<HTMLDivElement>(null);
    const events = useRef(new WeakMap<Element, string>());
    // The event that holds the focus, which the calendar draws anew as its record changes.
    const focused = useRef<string | null>(null);

    const shows = calendarRows({ calendar, resource, base, panelPath, can, recordUrls, list, zone, edit });
    // The calendar draws every event anew for another array.
    const { events: shown } = useKept({ events: shows.events(rows, held) });
    const rowsOn = (day: Date) => shows.rowsOn(rows, day);
    const wordsOf = (span: CalendarSpan) => spanWords(calendar, span, zone, locale);
    const save = (change: ReturnType<typeof shows.writeTo>): boolean => {
        if (change) write(change);
        return change !== null;
    };

    const release = (message: 'drop' | 'cancel') => {
        if (!held) return;
        const row = states.get(held.key)!;
        const span = message === 'drop' ? held.to : held.from;
        announce(t(`table.calendar.${message}`, { label: shows.titleOf(row), when: wordsOf(span) }));
        if (message === 'drop') save(shows.writeTo(row, held.to));
        setHeld(null);
    };
    const onGrab = ({ nativeEvent }: KeyboardEvent<HTMLElement>) => {
        const element = (nativeEvent.target as Element).closest('[data-event]');
        const row = states.get((element && events.current.get(element)) ?? '');
        const grabbed = held ? null : shows.grabbed(nativeEvent, row);
        if (!row || !grabbed) return;
        setHeld(grabbed);
        announce(t('table.calendar.grab', { label: shows.titleOf(row), when: wordsOf(grabbed.to) }));
    };
    const onHeldKey = useEffectEvent((event: globalThis.KeyboardEvent) => {
        const row = held && states.get(held.key);
        if (!row) return;
        const to = shows.heldKey(event, row, held, { view, timed, rtl: direction === 'rtl', days: days.current });
        if (to === null) return;
        if (to === 'drop' || to === 'cancel') return release(to);
        setHeld({ ...held, to });
        announce(t('table.calendar.move', { label: shows.titleOf(row), when: wordsOf(to) }));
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
        return refocusEvent(grid.current!, (element) => events.current.get(element) === key);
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
                    {...calendarOptions(view, { timed, narrow: isNarrow, color })}
                    plugins={plugins}
                    initialDate={date}
                    now={() => nativeText(new Date().toISOString(), {}, timeZone, 19)}
                    timeZone={zone}
                    locale={locale}
                    direction={direction}
                    firstDay={weekStart}
                    moreLinkClick={({ date }) => {
                        onVisit({ calendar: 'day', date: dayText(date, zone) });
                        return 'none';
                    }}
                    moreLinkText={(count) => t('table.calendar.more', { count })}
                    noEventsText={t('table.calendar.empty')}
                    allDayText={t('table.calendar.all_day')}
                    events={marksDays ? NO_EVENTS : shown}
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
                                colors={shows.dotColors(rowsOn(day.date))}
                            />
                        ) : (
                            <DayNumber isToday={day.isToday}>{day.dayNumberText}</DayNumber>
                        )
                    }
                    navLinks={marksDays}
                    navLinkHint={(text, day) => {
                        const titles = rowsOn(day).map(shows.titleOf);
                        return titles.length > 0
                            ? t('table.calendar.show_day', { date: text, titles: titles.join(', ') })
                            : text;
                    }}
                    navLinkDayClick={(day) => {
                        // The day's first record takes the focus, and the scroll, in the agenda.
                        focused.current = rowsOn(day)[0]?.key ?? null;
                        onVisit({ calendar: 'agenda', date: dayText(day, zone) });
                    }}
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
                    eventContent={({ event, timeText, timeClass, titleClass }) => (
                        <>
                            {timeText && <bdi className={timeClass}>{timeText}</bdi>}{' '}
                            <bdi className={titleClass}>{event.title || '\u00a0'}</bdi>
                        </>
                    )}
                    datesSet={({ start, end }) => {
                        days.current = { start, end };
                    }}
                    viewDidMount={({ el }) => {
                        if (timed) focusableHours(el);
                    }}
                    eventDidMount={({ el, event, isMirror }) => {
                        if (isMirror) return;
                        const row = states.get(event.id);
                        el.dataset.event = '';
                        events.current.set(el, event.id);
                        if (row && shows.canMove(row)) el.setAttribute('aria-describedby', instructions);
                        if (row && el.tabIndex === 0 && el.tagName !== 'A') el.setAttribute('role', 'button');
                    }}
                    eventClick={({ event, jsEvent }) => {
                        const row = states.get(event.id);
                        if (row) shows.open(row, jsEvent, onPreview);
                    }}
                    eventDrop={({ event, revert }) => {
                        if (!save(shows.dropped(states.get(event.id)!, event))) revert();
                    }}
                    eventResize={({ event, revert }) => {
                        if (!save(shows.resized(states.get(event.id)!, event))) revert();
                    }}
                    selectable={createUrl !== null}
                    select={(dates) =>
                        router.visit(slotUrl(createUrl!, calendar, selectedSlot(calendar, dates, zone), zone))
                    }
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

function useMonthRoom(frame: RefObject<HTMLElement | null>) {
    const [room, setRoom] = useState(WIDE_MONTH);
    useLayoutEffect(() => (frame.current ? watchMonthRoom(frame.current, setRoom) : undefined), [frame]);
    return room;
}

const NO_EVENTS: EventInput[] = [];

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
function MarkedDay({ number, isToday, colors }: { number: string; isToday: boolean; colors: Color[] }) {
    return (
        <>
            <DayNumber isToday={isToday}>{number}</DayNumber>
            <span className="flex h-2 items-center gap-1">
                {colors.map((color, index) => (
                    <span key={index} data-dot="" className={cn('size-2 rounded-full', colorClass(color, 'mark'))} />
                ))}
            </span>
        </>
    );
}
