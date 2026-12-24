import type { CalendarOptions } from '@fullcalendar/vue3';
import dayGrid from '@fullcalendar/vue3/daygrid';
import interaction from '@fullcalendar/vue3/interaction';
import list from '@fullcalendar/vue3/list';
import timeGrid from '@fullcalendar/vue3/timegrid';
import '@fullcalendar/vue3/skeleton.css';
import type { CalendarView } from '@halogenhq/core';
import { cn } from '@/lib/cn';

export const plugins = [dayGrid, timeGrid, list, interaction];

export const FC_VIEWS: Record<CalendarView, string> = {
    month: 'dayGridMonth',
    week: 'timeGridWeek',
    day: 'timeGridDay',
    agenda: 'listMonth',
};

const line = 'border border-border';

// The grid's look, on the panel's tokens over the calendar's structural stylesheet.
export const appearance: CalendarOptions = {
    className: 'text-sm',
    tableHeaderClass: 'bg-card-muted',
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

export const DAY_GRIDS = { month: 'dayGridMonth', week: 'dayGridWeek', day: 'dayGridDay' };
