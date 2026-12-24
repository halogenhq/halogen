import type { Calendar, CalendarView, Records, ResourceRecord } from './contract.gen';
import { MIDNIGHT, partsOf, wireOf } from './date-time';

export const CALENDAR_VIEWS: CalendarView[] = ['month', 'week', 'day', 'agenda'];

// When a record starts and ends as the wire holds them: an instant in UTC, a wall time, or a date, whose end is the last
// day.
export type CalendarSpan = { start: string; end: string | null };

export type CalendarStep = { days?: number; minutes?: number };

// The time of a day that a new record starts at when the user selects days alone, and how long it takes.
const SLOT = { start: '09:00:00', minutes: 60 };

function plainDate(date: string, { months = 0, days = 0 }: { months?: number; days?: number }): string {
    const [year, month, day] = date.split('-').map(Number);
    return new Date(Date.UTC(year, month - 1 + months, day + days)).toISOString().slice(0, 10);
}

// The date that the next period of the view shows, or the one before it.
export function steppedDate(view: CalendarView, date: string, by: 1 | -1): string {
    if (view === 'week') return plainDate(date, { days: 7 * by });
    if (view === 'day') return plainDate(date, { days: by });
    return plainDate(`${date.slice(0, 8)}01`, { months: by });
}

// Node's ICU puts thin spaces around a range's dash where Chrome's puts plain ones, and the browser hydrates what the
// server wrote.
function rangeText(format: Intl.DateTimeFormat, start: Date, end: Date): string {
    return format.formatRange(start, end).replaceAll('\u2009', ' ');
}

export function periodTitle(view: CalendarView, date: string, weekStart: number, locale: string): string {
    const at = (day: string) => new Date(`${day}T00:00:00Z`);
    const format = (options: Intl.DateTimeFormatOptions) =>
        new Intl.DateTimeFormat(locale, { ...options, timeZone: 'UTC' });
    if (view === 'day') return format({ dateStyle: 'full' }).format(at(date));
    if (view === 'week') {
        const first = plainDate(date, { days: -((at(date).getUTCDay() - weekStart + 7) % 7) });
        const day = format({ day: 'numeric', month: 'short', year: 'numeric' });
        return rangeText(day, at(first), at(plainDate(first, { days: 6 })));
    }
    return format({ month: 'long', year: 'numeric' }).format(at(date));
}

// None for a record without a start, which the server leaves out.
export function spanOf(calendar: Calendar, record: ResourceRecord): CalendarSpan | null {
    const start = record[calendar.start];
    if (typeof start !== 'string') return null;
    const end = calendar.end && record[calendar.end];
    return { start, end: typeof end === 'string' ? end : null };
}

export function dayAfter(date: string): string {
    return plainDate(date, { days: 1 });
}

export function dayBefore(date: string): string {
    return plainDate(date, { days: -1 });
}

// The moment `step` later on the clock of the time zone, so that a move across a daylight saving change keeps the time
// of day.
export function shifted(calendar: Calendar, value: string, step: CalendarStep, zone: string): string {
    const { date, time } = partsOf(value, calendar, zone);
    if (date === null) return value;
    const at = new Date(`${date}T${time ?? MIDNIGHT}Z`);
    at.setUTCDate(at.getUTCDate() + (step.days ?? 0));
    at.setUTCMinutes(at.getUTCMinutes() + (step.minutes ?? 0));
    const text = at.toISOString();
    return wireOf({ date: text.slice(0, 10), time: text.slice(11, 19) }, calendar, zone) ?? value;
}

export function movedSpan(calendar: Calendar, span: CalendarSpan, step: CalendarStep, zone: string): CalendarSpan {
    return {
        start: shifted(calendar, span.start, step, zone),
        end: span.end && shifted(calendar, span.end, step, zone),
    };
}

// None once the end would pass the start.
export function resizedSpan(
    calendar: Calendar,
    span: CalendarSpan,
    step: CalendarStep,
    zone: string,
): CalendarSpan | null {
    const end = shifted(calendar, span.end ?? span.start, step, zone);
    const length = Date.parse(end) - Date.parse(span.start);
    return length > 0 || (calendar.withoutTime && length === 0) ? { ...span, end } : null;
}

// What `PATCH {record}/columns/{column}` takes for the change from one span to another, or none when nothing changed.
export function spanWrite(
    calendar: Calendar,
    from: CalendarSpan,
    to: CalendarSpan,
): { column: string; body: { value: string | null; end?: string } } | null {
    if (!isSame(to.start, from.start))
        return { column: calendar.start, body: { value: to.start, ...(to.end && { end: to.end }) } };
    if (calendar.end && !isSame(to.end, from.end)) return { column: calendar.end, body: { value: to.end } };
    return null;
}

// The server writes a moment with more digits than the browser does.
function isSame(a: string | null, b: string | null): boolean {
    return a === b || (!!a && !!b && Date.parse(a) === Date.parse(b));
}

export function withSpan(
    records: Records,
    calendar: Calendar,
    keyName: string,
    key: string,
    { start, end }: CalendarSpan,
): Records {
    return {
        ...records,
        data: records.data.map((record) =>
            String(record[keyName]) === key
                ? { ...record, [calendar.start]: start, ...(calendar.end && { [calendar.end]: end }) }
                : record,
        ),
    };
}

// The create page with the start and the end filled in. Days without a time start the record in the morning.
export function slotUrl(createUrl: string, calendar: Calendar, slot: CalendarSpan, zone: string): string {
    const params = new URLSearchParams({ [`fill[${calendar.start}]`]: slot.start });
    if (calendar.end) params.set(`fill[${calendar.end}]`, slot.end ?? shifted(calendar, slot.start, SLOT, zone));
    return `${createUrl}?${params}`;
}

export function daysSlot(calendar: Calendar, first: string, last: string, zone: string): CalendarSpan {
    if (calendar.withoutTime) return { start: first, end: last };
    const at = (date: string) => wireOf({ date, time: SLOT.start }, calendar, zone) ?? date;
    return { start: at(first), end: shifted(calendar, at(last), { minutes: SLOT.minutes }, zone) };
}

// A date and a wall time read the same in every zone.
export function calendarZone(calendar: Calendar, timeZone: string): string {
    return calendar.withoutTime || calendar.withoutTimezone ? 'UTC' : timeZone;
}

// The day in the zone, on whose midnight a grid of days hands it over.
export function dayText(day: Date, zone: string): string {
    return partsOf(day.toISOString(), {}, zone).date!;
}

export function takesDay(calendar: Calendar, span: CalendarSpan, day: string, zone: string): boolean {
    const dayOf = (value: string) => partsOf(value, calendar, zone).date ?? '';
    return dayOf(span.start) <= day && day <= dayOf(span.end ?? span.start);
}

// As a screen reader hears where a record stands.
export function spanWords(calendar: Calendar, { start, end }: CalendarSpan, zone: string, locale: string): string {
    const at = (value: string) => new Date(calendar.withoutTimezone ? `${value.slice(0, 19)}Z` : value);
    const format = new Intl.DateTimeFormat(locale, {
        dateStyle: 'full',
        ...(!calendar.withoutTime && { timeStyle: 'short' }),
        timeZone: zone,
    });
    return end ? rangeText(format, at(start), at(end)) : format.format(at(start));
}

// A moment that the calendar's grid hands over, with its text in the calendar's zone, as the wire holds it.
export function momentOf(calendar: Calendar, at: Date, text: string): string {
    if (calendar.withoutTime) return text.slice(0, 10);
    return calendar.withoutTimezone ? text.slice(0, 19) : at.toISOString();
}

// Where the user put an event on the grid, which ends a run of days on the day after its last.
export function placedSpan(
    calendar: Calendar,
    event: { start: Date | null; startStr: string; end: Date | null; endStr: string },
): CalendarSpan {
    const end = event.end && momentOf(calendar, event.end, event.endStr);
    return {
        start: momentOf(calendar, event.start!, event.startStr),
        end: end && calendar.withoutTime ? dayBefore(end) : end,
    };
}

export const SNAP_MINUTES = 15;

// How far an arrow key moves the held record: along the hours of a day in a grid of hours, else over the days.
export function keyStep(key: string, view: CalendarView, timed: boolean, rtl: boolean): CalendarStep | null {
    const across = rtl ? -1 : 1;
    const down = view === 'month' ? 7 : 1;
    switch (key) {
        case 'ArrowLeft':
            return { days: -across };
        case 'ArrowRight':
            return { days: across };
        case 'ArrowUp':
            return timed ? { minutes: -SNAP_MINUTES } : { days: -down };
        case 'ArrowDown':
            return timed ? { minutes: SNAP_MINUTES } : { days: down };
        default:
            return null;
    }
}

// Whether the record starts on one of the days that the calendar shows, whose end is the midnight after the last.
export function startsWithin({ start }: CalendarSpan, days: { start: Date; end: Date }): boolean {
    const at = Date.parse(start);
    return at >= days.start.getTime() && at < days.end.getTime();
}
