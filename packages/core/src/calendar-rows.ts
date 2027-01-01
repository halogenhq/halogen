import { router, type PageProps } from '@inertiajs/core';
import { addDays } from '@ui-sdk/core/date';
import {
    daysSlot,
    dayText,
    keyStep,
    momentOf,
    movedSpan,
    placedSpan,
    resizedSpan,
    spanOf,
    spanWrite,
    startsWithin,
    takesDay,
    withSpan,
    type CalendarSpan,
} from './calendar-span';
import type { CellEdit } from './cell-write';
import { isColor } from './color-map';
import type {
    Calendar,
    CalendarView,
    Color,
    RecordAbilities,
    Records,
    RecordUrls,
    Resource,
    ResourceRecord,
} from './contract.gen';
import { recordTitle, rowTarget } from './record';
import { isPanelUrl } from './url';

// The most dots that a day of a narrow month has the room for.
const DOTS = 3;

// What the calendar reads of a renderer's row.
export type CalendarRow = {
    key: string;
    record: ResourceRecord;
    // Whether a click does more than follow the row's link.
    clicks: boolean;
};

// A record that the user moves with the keyboard, from where it was to where it is.
export type HeldRecord = { key: string; from: CalendarSpan; to: CalendarSpan };

export type CalendarRowsOptions<Row extends CalendarRow> = {
    calendar: Calendar;
    resource: Resource;
    // The resource's address, which its records open under.
    base: string;
    panelPath: string;
    can: RecordAbilities;
    recordUrls: RecordUrls;
    // The list's query, which the links to its records carry.
    list: string | undefined;
    // The calendar's own (`calendarZone`).
    zone: string;
    // `null` where the user may not change the record.
    edit: (row: Row, column: string) => CellEdit | null;
};

// Where the user dropped an event of the grid, as FullCalendar gives it.
type PlacedEvent = Parameters<typeof placedSpan>[1];

// What the records of a calendar show and take from the user.
export function calendarRows<Row extends CalendarRow>({
    calendar,
    resource,
    base,
    panelPath,
    can,
    recordUrls,
    list,
    zone,
    edit,
}: CalendarRowsOptions<Row>) {
    const canWrite = (row: Row, column: string | undefined) => !!column && edit(row, column) !== null;
    const canMove = (row: Row) => {
        const { end } = spanOf(calendar, row.record) ?? { end: null };
        return !calendar.withoutMoves && canWrite(row, calendar.start) && (end === null || canWrite(row, calendar.end));
    };
    const canResize = (row: Row) => !calendar.withoutMoves && canWrite(row, calendar.end);
    const titleOf = ({ record }: Row) =>
        calendar.title ? String(record[calendar.title] ?? '') : recordTitle(resource, record);
    const colorOf = ({ record }: Row) => (isColor(record.$layoutColor) ? record.$layoutColor : undefined);
    // An event leads to its record's page whatever a click on a row does, unless that opens the preview.
    const previews = (row: Row) => resource.table.recordClick === 'preview' && row.clicks;
    const page = { ...resource, table: { ...resource.table, recordClick: undefined } };
    const targetOf = (row: Row) =>
        previews(row)
            ? null
            : rowTarget({ resource: page, record: row.record, base, panelPath, recordUrls, can, list });
    // What moves the record to `to`, or none where nothing changes or the user may not write it.
    const writeTo = (row: Row, to: CalendarSpan) => {
        const from = spanOf(calendar, row.record);
        const change = from && spanWrite(calendar, from, to);
        const cell = change && edit(row, change.column);
        if (!cell) return null;
        const optimistic = (props: PageProps) => ({
            records: withSpan(props.records as Records, calendar, resource.recordRouteKeyName, row.key, to),
        });
        return {
            method: 'patch' as const,
            url: cell.url,
            version: cell.version,
            data: () => change.body,
            optimistic,
        };
    };
    return {
        canMove,
        titleOf,
        writeTo,
        // The events of FullCalendar, with the one that the user holds where it is.
        events: (rows: Row[], held: HeldRecord | null) =>
            rows.flatMap((row) => {
                const span = held?.key === row.key ? held.to : spanOf(calendar, row.record);
                if (!span) return [];
                const url = targetOf(row)?.url;
                return [
                    {
                        id: row.key,
                        title: titleOf(row),
                        start: span.start,
                        end: (calendar.withoutTime ? span.end && addDays(span.end, 1) : span.end) ?? undefined,
                        allDay: !!calendar.withoutTime,
                        url,
                        interactive: !!url || previews(row),
                        startEditable: canMove(row),
                        durationEditable: canResize(row),
                        extendedProps: { color: colorOf(row) },
                    },
                ];
            }),
        // The records of a day.
        rowsOn: (rows: Row[], day: Date) =>
            rows.filter((row) => {
                const span = spanOf(calendar, row.record);
                return !!span && takesDay(calendar, span, dayText(day, zone), zone);
            }),
        // Those of the dots that stand for a day's records where their titles have no room.
        dotColors: (rows: Row[]): Color[] =>
            rows.slice(0, DOTS).map((row) => colorOf(row) ?? calendar.color ?? 'primary'),
        // What a drop writes. A record without an end keeps none.
        dropped: (row: Row, event: PlacedEvent) => {
            const to = placedSpan(calendar, event);
            const { end } = spanOf(calendar, row.record)!;
            return writeTo(row, end === null ? { ...to, end } : to);
        },
        resized: (row: Row, event: PlacedEvent) => {
            const { start } = spanOf(calendar, row.record)!;
            return writeTo(row, { ...placedSpan(calendar, event), start });
        },
        // Where the user presses the space bar on an event, the record that they take hold of.
        grabbed: (event: KeyboardEvent, row: Row | undefined): HeldRecord | null => {
            const span = row && spanOf(calendar, row.record);
            if (event.key !== ' ' || !span || !canMove(row)) return null;
            event.preventDefault();
            return { key: row.key, from: span, to: span };
        },
        // What a key does to the record that the user holds: a drop, a cancel or where it moves, or nothing.
        heldKey: (
            event: KeyboardEvent,
            row: Row,
            { to: at }: HeldRecord,
            { view, timed, rtl, days }: HeldPlace,
        ): 'drop' | 'cancel' | CalendarSpan | null => {
            const action = heldAction(event);
            if (action !== 'move') return action;
            const step = keyStep(event.key, view, timed, rtl);
            if (!step || (event.shiftKey && !canResize(row))) return null;
            const to = event.shiftKey ? resizedSpan(calendar, at, step, zone) : movedSpan(calendar, at, step, zone);
            return to && (!days || startsWithin(to, days)) ? to : null;
        },
        // Follows a click on an event, but one that asks for another tab or leaves the panel, which stays the browser's.
        open: (row: Row, click: MouseEvent, onPreview: (key: string) => void) => {
            if (previews(row)) return onPreview(row.key);
            const target = targetOf(row);
            const newTab = click.metaKey || click.ctrlKey || click.shiftKey;
            if (!target || newTab || !isPanelUrl(target.url, panelPath)) return;
            click.preventDefault();
            router.visit(target.url);
        },
    };
}

// What a key does to the record that the user holds: a drop, a cancel, or a move by the key's own step. The page keeps the
// keys that are none of it.
export function heldAction(event: KeyboardEvent): 'drop' | 'cancel' | 'move' | null {
    if (event.altKey || event.ctrlKey || event.metaKey || event.key === 'Shift') return null;
    if (event.key === 'Tab') return 'cancel';
    event.preventDefault();
    event.stopPropagation();
    if (event.key === ' ' || event.key === 'Enter') return 'drop';
    return event.key === 'Escape' ? 'cancel' : 'move';
}

// `days` are those that the calendar shows, once it has drawn them.
type HeldPlace = { view: CalendarView; timed: boolean; rtl: boolean; days: { start: Date; end: Date } | null };

// What the user selected on the grid for a new record, as FullCalendar gives it.
export function selectedSlot(
    calendar: Calendar,
    { start, startStr, end, endStr, allDay }: SelectedDates,
    zone: string,
): CalendarSpan {
    if (allDay) return daysSlot(calendar, startStr.slice(0, 10), addDays(endStr.slice(0, 10), -1), zone);
    return { start: momentOf(calendar, start, startStr), end: momentOf(calendar, end, endStr) };
}

type SelectedDates = { start: Date; startStr: string; end: Date; endStr: string; allDay: boolean };
