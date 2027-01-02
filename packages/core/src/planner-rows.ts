import type { PageProps } from '@inertiajs/core';
import { calendarRows, heldAction, type CalendarRow, type CalendarRowsOptions } from './calendar-rows';
import { movedSpan, resizedSpan, spanOf, withSpan, type CalendarSpan } from './calendar-span';
import type {
    Color,
    Filter,
    FilterValue,
    Planner,
    PlannerRow,
    PlannerView,
    Records,
    ResourceRecord,
    UnavailableTime,
} from './contract.gen';
import { filteredLanes } from './filtered-lanes';
import { drawnSpan, drawnTimes, plannerKeyStep, startsIn, type DrawnTimes, type PlannerDays } from './planner-span';
import type { RecordWrite } from './writes';

// A row of the planner. That of the records without a related one has an empty key.
export type PlannerLane = { key: string; label: string; unavailable: UnavailableTime[] };

// Where a record is: its time, and the key of its row.
export type PlannerPlace = CalendarSpan & { lane: string };

// A record that the user moves with the keyboard, from where it was to where it is.
export type HeldPlannerRecord = { key: string; from: PlannerPlace; to: PlannerPlace };

// A record as the grid draws it.
export type PlannerRecord = DrawnTimes & {
    key: string;
    title: string;
    // Its own, in place of the planner's.
    color: Color | undefined;
    place: PlannerPlace;
    // Its page, unless a click on it opens the preview or nothing.
    url: string | undefined;
    isOpened: boolean;
    canMove: boolean;
    canResize: boolean;
};

export type PlannerRowsOptions<Row extends CalendarRow> = Omit<CalendarRowsOptions<Row>, 'calendar'> & {
    planner: Planner;
};

// The rows that the page brought, of those that the list's filter of the same relation leaves in.
export function plannerLanes(
    planner: Planner,
    rows: PlannerRow[],
    filters: Filter[],
    values: Record<string, FilterValue>,
    blank: string,
): PlannerLane[] {
    const lanes = rows.map(({ value, label, unavailable = [] }) => ({
        key: value ?? '',
        label: value === null ? blank : (label ?? value),
        unavailable,
    }));
    return filteredLanes(lanes, { column: planner.row }, filters, values);
}

// How many of the records stand in the rows, which hold as many related ones as the planner takes.
export function countInLanes(planner: Planner, lanes: PlannerLane[], records: ResourceRecord[]): number {
    const keys = new Set(lanes.map(({ key }) => key));
    return records.filter((record) => keys.has(laneOf(planner, record))).length;
}

// What the records of a planner show and take from the user.
export function plannerRows<Row extends CalendarRow>({ planner, ...options }: PlannerRowsOptions<Row>) {
    const { resource, zone, edit } = options;
    const calendar = calendarRows<Row>({ ...options, calendar: planner });
    const placeOf = ({ record }: Row): PlannerPlace | null => {
        const span = spanOf(planner, record);
        return span && { ...span, lane: laneOf(planner, record) };
    };
    const canChangeLane = (row: Row) => calendar.canMove(row) && edit(row, planner.row) !== null;
    // What moves the record to `to`, or none where nothing changes or the user may not write it. Another row goes with the
    // record's start, whether that changes or not.
    const writeTo = (row: Row, to: PlannerPlace): RecordWrite | null => {
        const from = placeOf(row);
        if (!from) return null;
        if (to.lane === from.lane) return calendar.writeTo(row, to);
        const cell = canChangeLane(row) ? edit(row, planner.start) : null;
        if (!cell) return null;
        return {
            method: 'patch',
            url: cell.url,
            version: cell.version,
            data: () => ({ value: to.start, ...(to.end && { end: to.end }), row: to.lane || null }),
            optimistic: (props: PageProps) => ({
                records: withPlace(props.records as Records, planner, resource.recordRouteKeyName, row.key, to),
            }),
        };
    };
    return {
        placeOf,
        canMove: calendar.canMove,
        canChangeLane,
        titleOf: calendar.titleOf,
        open: calendar.open,
        writeTo,
        // The records in the rows of `lanes`, with the one that the user holds where it is.
        drawn: (rows: Row[], held: HeldPlannerRecord | null, lanes: PlannerLane[]): PlannerRecord[] => {
            const keys = new Set(lanes.map(({ key }) => key));
            return rows.flatMap((row) => {
                const place = held?.key === row.key ? held.to : placeOf(row);
                const [event] = calendar.events([row], null);
                if (!place || !event || !keys.has(place.lane)) return [];
                return [
                    {
                        ...drawnTimes(planner, place, zone),
                        key: row.key,
                        title: event.title,
                        color: event.extendedProps.color,
                        place,
                        url: event.url,
                        isOpened: event.interactive,
                        canMove: event.startEditable,
                        canResize: event.durationEditable,
                    },
                ];
            });
        },
        // What a drop writes, `step` later in the row `lane`. A record without an end keeps none.
        dropped: (row: Row, step: { minutes: number }, lane: string | undefined) => {
            const from = placeOf(row);
            if (!from) return null;
            const span = step.minutes ? movedSpan(planner, from, step, zone) : from;
            return writeTo(row, { ...span, lane: lane ?? from.lane });
        },
        resized: (row: Row, step: { minutes: number }) => {
            const from = placeOf(row);
            const to = from && resizedSpan(planner, drawnSpan(planner, from, zone), step, zone);
            return to && writeTo(row, { ...to, lane: from.lane });
        },
        // Where the user presses the space bar on a record, the one that they take hold of.
        grabbed: (event: KeyboardEvent, row: Row): HeldPlannerRecord | null => {
            const place = placeOf(row);
            return place && calendar.grabbed(event, row) ? { key: row.key, from: place, to: place } : null;
        },
        // What a key does to the record that the user holds: a drop, a cancel or where it moves, or nothing.
        heldKey: (
            event: KeyboardEvent,
            row: Row,
            { to: at }: HeldPlannerRecord,
            { view, days, lanes, rtl }: { view: PlannerView; days: PlannerDays; lanes: PlannerLane[]; rtl: boolean },
        ): 'drop' | 'cancel' | PlannerPlace | null => {
            const action = heldAction(event);
            if (action !== 'move') return action;
            if (event.key === 'ArrowUp' || event.key === 'ArrowDown') {
                const index = lanes.findIndex(({ key }) => key === at.lane) + (event.key === 'ArrowUp' ? -1 : 1);
                const lane = event.shiftKey || !canChangeLane(row) ? undefined : lanes[index];
                return lane ? { ...at, lane: lane.key } : null;
            }
            const step = plannerKeyStep(event.key, view, rtl);
            if (!step) return null;
            if (event.shiftKey) {
                const [drawn] = calendar.events([row], null);
                const to = drawn?.durationEditable
                    ? resizedSpan(planner, drawnSpan(planner, at, zone), step, zone)
                    : null;
                return to && { ...to, lane: at.lane };
            }
            const to = { ...movedSpan(planner, at, step, zone), lane: at.lane };
            return startsIn(planner, to, days, zone) ? to : null;
        },
    };
}

function laneOf(planner: Planner, record: ResourceRecord): string {
    const value = record[planner.row];
    return value === null || value === undefined ? '' : String(value);
}

function withPlace(
    records: Records,
    planner: Planner,
    keyName: string,
    key: string,
    { lane, ...span }: PlannerPlace,
): Records {
    const moved = withSpan(records, planner, keyName, key, span);
    return {
        ...moved,
        data: moved.data.map((record) =>
            String(record[keyName]) === key ? { ...record, [planner.row]: lane || null } : record,
        ),
    };
}
