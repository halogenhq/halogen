/** @module @internal */

import { addDays, addMonths, startOfWeek } from '@ui-sdk/core/date';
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

// The days of a named range, both ends included, as `conformance/vectors/date-ranges.json` has them.
function rangeDays(range: DateRange, today: string, weekStart: number): [string, string] {
    const week = startOfWeek(today, weekStart);
    const [year, month] = today.split('-');
    const first = `${year}-${month}-01`;
    const quarter = addMonths(first, -((Number(month) - 1) % 3));
    switch (range) {
        case 'today':
            return [today, today];
        case 'yesterday':
            return [addDays(today, -1), addDays(today, -1)];
        case 'last_7_days':
            return [addDays(today, -6), today];
        case 'last_30_days':
            return [addDays(today, -29), today];
        case 'next_7_days':
            return [today, addDays(today, 6)];
        case 'next_30_days':
            return [today, addDays(today, 29)];
        case 'this_week':
            return [week, addDays(week, 6)];
        case 'last_week':
            return [addDays(week, -7), addDays(week, -1)];
        case 'this_month':
            return [first, addDays(addMonths(first, 1), -1)];
        case 'last_month':
            return [addMonths(first, -1), addDays(first, -1)];
        case 'this_quarter':
            return [quarter, addDays(addMonths(quarter, 3), -1)];
        case 'last_quarter':
            return [addMonths(quarter, -3), addDays(quarter, -1)];
        case 'this_year':
            return [`${year}-01-01`, `${year}-12-31`];
        case 'before_today':
            return ['', addDays(today, -1)];
        case 'after_today':
            return [addDays(today, 1), ''];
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
