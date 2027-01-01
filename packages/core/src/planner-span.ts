import { addDays, addMonths, startOfWeek } from '@ui-sdk/core/date';
import { shifted, SNAP_MINUTES, type CalendarSpan, type CalendarStep } from './calendar-span';
import type { Planner, PlannerView, TableQuery, UnavailableTime } from './contract.gen';
import { MIDNIGHT, partsOf } from './date-time';

// What a record without an end takes.
const LENGTH = { minutes: 60 };

// The first and the last day that the planner shows.
export type PlannerDays = { first: string; last: string };

// A stretch as the grid draws it: the dates and the times of the planner's clock without an offset, or whole days, which
// end on the day after the last.
export type DrawnTimes = { start: string; end: string; allDay: boolean };

// A planner of dates has no hours for a day to show.
export function plannerViews({ withoutTime }: Planner): PlannerView[] {
    return withoutTime ? ['week', 'month'] : ['day', 'week', 'month'];
}

export function plannerView(planner: Planner, query: Pick<TableQuery, 'planner'>): PlannerView {
    return query.planner ?? planner.defaultView ?? plannerViews(planner)[0];
}

export function plannerDays(view: PlannerView, date: string, weekStart: number): PlannerDays {
    if (view === 'day') return { first: date, last: date };
    const first = view === 'week' ? startOfWeek(date, weekStart) : `${date.slice(0, 8)}01`;
    return { first, last: view === 'week' ? addDays(first, 6) : addDays(addMonths(first, 1), -1) };
}

// The date and the time that the planner's clock shows, or the date alone for a planner of dates.
function wallOf(planner: Planner, value: string, zone: string): string {
    const { date, time } = partsOf(value, planner, zone);
    return time === null ? (date ?? '') : `${date}T${time}`;
}

function wallAfter(wall: string, minutes: number): string {
    return new Date(Date.parse(`${wall}Z`) + minutes * 60_000).toISOString().slice(0, 19);
}

// Until when the grid draws the record, which the user resizes from.
export function drawnSpan(planner: Planner, span: CalendarSpan, zone: string): { start: string; end: string } {
    const { start, end } = span;
    return { start, end: end ?? (planner.withoutTime ? start : shifted(planner, start, LENGTH, zone)) };
}

export function drawnTimes(planner: Planner, span: CalendarSpan, zone: string): DrawnTimes {
    const drawn = drawnSpan(planner, span, zone);
    const start = wallOf(planner, drawn.start, zone);
    const end = wallOf(planner, drawn.end, zone);
    if (planner.withoutTime) return { start, end: addDays(end, 1), allDay: true };
    // One that the clocks go back in may end before it starts.
    return { start, end: end > start ? end : wallAfter(start, SNAP_MINUTES), allDay: false };
}

const opening = (time: string) => Number(time.slice(0, 2));
const closing = (time: string) => opening(time) + (Number(time.slice(3, 5)) > 0 ? 1 : 0);
const timeOf = (hour: number) => `${String(hour).padStart(2, '0')}:00`;

// The full hours of `day` that hold the planner's own and what it draws outside them.
export function drawnHours({ hours }: Planner, day: string, drawn: DrawnTimes[]): { from: string; until: string } {
    const next = addDays(day, 1);
    let from = opening(hours?.from ?? '00:00');
    let until = closing(hours?.until ?? '24:00');
    for (const { start, end } of drawn) {
        if (start >= next || end <= `${day}T${MIDNIGHT}`) continue;
        from = Math.min(from, start < day ? 0 : opening(start.slice(11)));
        until = Math.max(until, end >= next ? 24 : closing(end.slice(11)));
    }
    return { from: timeOf(from), until: timeOf(until) };
}

// Where the grid shades a row that isn't free: the time itself in a day, and in a week or a month the days that it isn't
// free at all, by the planner's hours.
export function shadedTimes(
    planner: Planner,
    view: PlannerView,
    unavailable: UnavailableTime[],
    { first, last }: PlannerDays,
    zone: string,
): DrawnTimes[] {
    const walls = unavailable.map(({ start, end }) => ({
        start: wallOf(planner, start, zone),
        end: wallOf(planner, end, zone),
        allDay: false,
    }));
    if (view === 'day') return walls;
    const { from, until } = planner.hours ?? { from: '00:00', until: '24:00' };
    const isTaken = (day: string) => {
        const opens = planner.withoutTime ? day : `${day}T${from}:00`;
        const closes = planner.withoutTime
            ? day
            : until === '24:00'
              ? `${addDays(day, 1)}T${MIDNIGHT}`
              : `${day}T${until}:00`;
        return walls.some(({ start, end }) => start <= opens && end >= closes);
    };
    const shaded: DrawnTimes[] = [];
    for (let day = first; day <= last; day = addDays(day, 1)) {
        if (!isTaken(day)) continue;
        const before = shaded.at(-1);
        if (before?.end === day) before.end = addDays(day, 1);
        else shaded.push({ start: day, end: addDays(day, 1), allDay: true });
    }
    return shaded;
}

// How far an arrow key moves the held record along its row: over the hours of a day, else over the days.
export function plannerKeyStep(key: string, view: PlannerView, rtl: boolean): CalendarStep | null {
    if (key !== 'ArrowLeft' && key !== 'ArrowRight') return null;
    const by = (key === 'ArrowRight') === rtl ? -1 : 1;
    return view === 'day' ? { minutes: SNAP_MINUTES * by } : { days: by };
}

export function startsIn(planner: Planner, { start }: CalendarSpan, days: PlannerDays, zone: string): boolean {
    const day = wallOf(planner, start, zone).slice(0, 10);
    return day >= days.first && day <= days.last;
}
