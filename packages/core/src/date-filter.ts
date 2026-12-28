/** @module @internal */

import type { DateRange, FilterValue } from './contract.gen';
import type { MessageKey } from './i18n';

// A date filter's value is `from..until`, and an end that the range leaves open is empty. A named range gives the days
// that it stands for on `today`, in weeks that start on `weekStart`, from 0 for Sunday.
export function dateRange(value: FilterValue | undefined, today: string, weekStart: number): [string, string] {
    const named = namedRange(value);
    return named ? rangeDays(named, today, weekStart) : dateEnds(value);
}

export function dateEnds(value: FilterValue | undefined): [string, string] {
    if (typeof value !== 'string') return ['', ''];
    const [from = '', until = ''] = value.split('..');
    return [from, until];
}

export function toDateRange(from: string, until: string): FilterValue | undefined {
    return from || until ? `${from}..${until}` : undefined;
}

// An end is `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM`.
export function splitEnd(end: string): { date: string | null; time: string | null } {
    if (!end) return { date: null, time: null };
    const [date, time] = end.split('T');
    return { date: date || null, time: time ? time.slice(0, 5) : null };
}

export function joinEnd(date: string | null, time: string | null): string {
    if (!date) return '';
    return time ? `${date}T${time.slice(0, 5)}` : date;
}

// The panel shows dates in its time zone, whose today may not be the browser's.
export function todayIn(timeZone: string, now: Date = new Date()): string {
    const parts = new Intl.DateTimeFormat('en-US', {
        timeZone,
        year: 'numeric',
        month: '2-digit',
        day: '2-digit',
    }).formatToParts(now);
    const part = (type: Intl.DateTimeFormatPartTypes) => parts.find((piece) => piece.type === type)?.value ?? '';
    return `${part('year')}-${part('month')}-${part('day')}`;
}

// The days of a named range, both ends included, as `conformance/vectors/date-ranges.json` has them.
function rangeDays(range: DateRange, today: string, weekStart: number): [string, string] {
    const [year, month, day] = today.split('-').map(Number);
    const date = (y: number, m: number, d: number) => new Date(Date.UTC(y, m - 1, d)).toISOString().slice(0, 10);
    const week = day - ((new Date(today).getUTCDay() - weekStart + 7) % 7);
    const quarter = month - ((month - 1) % 3);
    switch (range) {
        case 'today':
            return [today, today];
        case 'yesterday':
            return [date(year, month, day - 1), date(year, month, day - 1)];
        case 'last_7_days':
            return [date(year, month, day - 6), today];
        case 'last_30_days':
            return [date(year, month, day - 29), today];
        case 'next_7_days':
            return [today, date(year, month, day + 6)];
        case 'next_30_days':
            return [today, date(year, month, day + 29)];
        case 'this_week':
            return [date(year, month, week), date(year, month, week + 6)];
        case 'last_week':
            return [date(year, month, week - 7), date(year, month, week - 1)];
        case 'this_month':
            return [date(year, month, 1), date(year, month + 1, 0)];
        case 'last_month':
            return [date(year, month - 1, 1), date(year, month, 0)];
        case 'this_quarter':
            return [date(year, quarter, 1), date(year, quarter + 3, 0)];
        case 'last_quarter':
            return [date(year, quarter - 3, 1), date(year, quarter, 0)];
        case 'this_year':
            return [date(year, 1, 1), date(year, 12, 31)];
        case 'before_today':
            return ['', date(year, month, day - 1)];
        case 'after_today':
            return [date(year, month, day + 1), ''];
    }
}

export const RANGE_LABELS: Record<DateRange, MessageKey> = {
    today: 'table.filters.date.today',
    yesterday: 'table.filters.date.yesterday',
    last_7_days: 'table.filters.date.last_7_days',
    last_30_days: 'table.filters.date.last_30_days',
    next_7_days: 'table.filters.date.next_7_days',
    next_30_days: 'table.filters.date.next_30_days',
    this_week: 'table.filters.date.this_week',
    last_week: 'table.filters.date.last_week',
    this_month: 'table.filters.date.this_month',
    last_month: 'table.filters.date.last_month',
    this_quarter: 'table.filters.date.this_quarter',
    last_quarter: 'table.filters.date.last_quarter',
    this_year: 'table.filters.date.this_year',
    before_today: 'table.filters.date.before_today',
    after_today: 'table.filters.date.after_today',
};

// In the order that a control lists them.
export const DATE_RANGES = Object.keys(RANGE_LABELS) as DateRange[];

export function namedRange(value: FilterValue | undefined): DateRange | null {
    return DATE_RANGES.find((range) => range === value) ?? null;
}
