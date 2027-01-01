import { colorClass } from './color-map';
import type { CalendarView, Color } from './contract.gen';
import { SNAP_MINUTES } from './calendar-span';

const line = 'border border-border';

const joined = (...classes: (string | false)[]) => classes.filter(Boolean).join(' ');

// An event of `calendarRows`, with its record's own color.
type ColoredEvent = { event: { extendedProps: { color?: Color } } };

// The grid's look, on the panel's tokens over the calendar's structural stylesheet, and what every calendar sets of its
// behaviour, by FullCalendar's names.
const COMMON = {
    className: 'text-sm',
    tableHeaderClass: 'bg-card-muted',
    dayHeaderClass: 'border border-transparent',
    dayHeaderDividerClass: 'border-b border-border',
    dayCellClass: ({ isOther }: { isOther: boolean }) => joined(line, isOther && 'bg-muted/50'),
    dayLaneClass: line,
    dayLaneInnerClass: 'mx-0.5',
    slotLaneClass: ({ isMinor }: { isMinor: boolean }) => joined(line, isMinor && 'border-dotted'),
    slotHeaderClass: 'min-h-[calc(1rem+1px)] justify-end border border-transparent',
    slotHeaderInnerClass: ({ isFirst }: { isFirst: boolean }) =>
        joined('relative -top-2 px-2 text-end text-xs text-muted-foreground tabular-nums', isFirst && 'invisible'),
    slotHeaderDividerClass: 'border-e border-border',
    fillerClass: 'border border-transparent',
    eventClass: ({ isDragging, isInteractive }: { isDragging: boolean; isInteractive: boolean }) =>
        joined(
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
    columnEventInnerClass: ({ isShort }: { isShort: boolean }) =>
        joined('flex px-1.5 py-0.5', isShort ? 'flex-row items-center gap-1' : 'flex-col'),
    columnEventTimeClass: 'overflow-hidden whitespace-nowrap tabular-nums opacity-80',
    columnEventTitleClass: 'min-w-0 overflow-hidden font-medium',
    columnEventAfterClass: ({ isEndResizable }: { isEndResizable: boolean }) =>
        isEndResizable ? 'inset-x-0 bottom-0 h-1.5 cursor-ns-resize' : undefined,
    rowEventAfterClass: ({ isEndResizable }: { isEndResizable: boolean }) =>
        isEndResizable ? 'inset-y-0 end-0 w-1.5 cursor-ew-resize' : undefined,
    listDayClass: 'flex border-b border-border last:border-b-0',
    listDayHeaderClass:
        'grid w-28 shrink-0 content-center px-4 py-3 text-xs text-muted-foreground @2xl/calendar:w-52 @2xl/calendar:grid-cols-[auto_1fr] @2xl/calendar:gap-x-3',
    listDayHeaderInnerClass: 'contents',
    listDayBodyClass: 'flex min-w-0 flex-1 flex-col justify-center py-1',
    listItemEventClass: 'relative px-4 py-2 hover:bg-accent',
    // A dot in the padding, for a record with a color of its own.
    listItemEventBeforeClass: ({ event }: ColoredEvent) =>
        event.extendedProps.color &&
        joined('absolute start-1 top-3.5 size-2 rounded-full', colorClass(event.extendedProps.color, 'mark')),
    listItemEventInnerClass:
        'flex min-w-0 flex-col gap-x-6 gap-y-0.5 text-sm @2xl/calendar:flex-row @2xl/calendar:items-baseline',
    listItemEventTimeClass: 'order-first w-40 shrink-0 text-muted-foreground tabular-nums',
    listItemEventTitleClass: 'min-w-0 font-medium',
    noEventsClass: 'flex min-h-48 items-center justify-center text-muted-foreground',
    rowMoreLinkClass: 'mx-0.5 rounded-md focus-visible:outline-2 focus-visible:outline-ring',
    rowMoreLinkInnerClass: 'px-1.5 py-0.5 text-xs text-muted-foreground hover:text-foreground max-sm:px-0.5',
    highlightClass: 'bg-primary/10',
    nowIndicatorLineClass: 'border-t border-destructive',
    dayCellTopInnerClass: ({ hasNavLink, isOther }: { hasNavLink: boolean; isOther: boolean }) =>
        joined(
            hasNavLink
                ? 'flex h-16 cursor-pointer flex-col items-center gap-1 pt-1 -outline-offset-2 focus-visible:outline-2 focus-visible:outline-ring'
                : 'm-1 inline-flex',
            isOther && 'text-muted-foreground',
        ),
    headerToolbar: false,
    fixedWeekCount: false,
    allDaySlot: false,
    nowIndicator: true,
    scrollTime: '08:00',
    slotDuration: '00:30',
    snapDuration: { minutes: SNAP_MINUTES },
    defaultTimedEventDuration: '01:00',
    forceEventDuration: true,
    eventDisplay: 'block',
    eventTimeFormat: { hour: 'numeric', minute: '2-digit', meridiem: 'short' },
    listDayFormat: { weekday: 'long', day: 'numeric' },
    listDayAltFormat: { month: 'short', year: 'numeric' },
    selectMirror: true,
} as const;

const TIMED_VIEWS = { month: 'dayGridMonth', week: 'timeGridWeek', day: 'timeGridDay', agenda: 'listMonth' };
const DAY_VIEWS = { ...TIMED_VIEWS, week: 'dayGridWeek', day: 'dayGridDay' };

// The options of FullCalendar that a view takes. `timed` for a grid of hours, and `narrow` for a month without room for
// its events' titles.
export function calendarOptions(view: CalendarView, { timed, narrow, color }: CalendarLook) {
    const isMonth = view === 'month';
    return {
        ...COMMON,
        initialView: (timed ? TIMED_VIEWS : DAY_VIEWS)[view],
        height: timed ? '70svh' : 'auto',
        dayMaxEvents: isMonth ? 3 : false,
        dayHeaderFormat: { weekday: 'short', ...(!isMonth && { day: 'numeric' as const }) },
        dayHeaderAlign: isMonth && !narrow ? 'start' : 'center',
        // A time that the user selects has no record, and so the calendar's color.
        blockEventClass: ({ event }: ColoredEvent) =>
            joined(
                'border text-foreground hover:brightness-97 dark:hover:brightness-110',
                colorClass(event.extendedProps.color ?? color, 'event'),
            ),
        // The sizes that the calendar sets once it has measured itself, given to the browser from the first paint: a week
        // of the month is a sixth of its ratio of 1.35, and a day's head stacks in a column of up to 80 px.
        dayRowClass: joined(line, isMonth && 'min-h-[calc(100cqw/8.1)]'),
        dayHeaderInnerClass: joined(
            'flex items-center gap-1.5 px-3 py-2 font-medium text-muted-foreground tabular-nums',
            view !== 'day' &&
                '@max-[38.5rem]/calendar:flex-col @max-[38.5rem]/calendar:gap-0 @max-[38.5rem]/calendar:px-0.5 @max-[38.5rem]/calendar:py-1.5',
        ),
    } as const;
}

type CalendarLook = { timed: boolean; narrow: boolean; color: Color };
