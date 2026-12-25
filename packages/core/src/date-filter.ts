import type { FilterValue } from './contract.gen';
import type { MessageKey } from './i18n';

// A date filter's value is `from..until`, and an end that the range leaves open is empty.
export function dateRange(value: FilterValue | undefined): [string, string] {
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

// The catalog's names of the preset ranges.
export const DATE_PRESETS = [
    'today',
    'yesterday',
    'last_7_days',
    'last_30_days',
    'this_month',
    'last_month',
    'this_year',
] as const;

export type DatePreset = (typeof DATE_PRESETS)[number];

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

export function presetRange(preset: DatePreset, today: string): [string, string] {
    const [year, month, day] = today.split('-').map(Number);
    const date = (y: number, m: number, d: number) => new Date(Date.UTC(y, m - 1, d)).toISOString().slice(0, 10);
    switch (preset) {
        case 'today':
            return [today, today];
        case 'yesterday': {
            const yesterday = date(year, month, day - 1);
            return [yesterday, yesterday];
        }
        case 'last_7_days':
            return [date(year, month, day - 6), today];
        case 'last_30_days':
            return [date(year, month, day - 29), today];
        case 'this_month':
            return [date(year, month, 1), today];
        case 'last_month':
            return [date(year, month - 1, 1), date(year, month, 0)];
        case 'this_year':
            return [date(year, 1, 1), today];
    }
}

export const PRESET_LABELS: Record<DatePreset, MessageKey> = {
    today: 'table.filters.date.today',
    yesterday: 'table.filters.date.yesterday',
    last_7_days: 'table.filters.date.last_7_days',
    last_30_days: 'table.filters.date.last_30_days',
    this_month: 'table.filters.date.this_month',
    last_month: 'table.filters.date.last_month',
    this_year: 'table.filters.date.this_year',
};
