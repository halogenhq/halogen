import type { FilterValue } from './contract.gen';

/** A date filter's value for its ends, `from..until`, or `undefined` when both are open. */
export function toDateRange(from: string, until: string): FilterValue | undefined {
    return from || until ? `${from}..${until}` : undefined;
}

/** An end of a date filter's range, `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM`, as its day and its time, `null` without one. */
export function splitEnd(end: string): { date: string | null; time: string | null } {
    if (!end) return { date: null, time: null };
    const [date, time] = end.split('T');
    return { date: date || null, time: time ? time.slice(0, 5) : null };
}

/** An end of a date filter's range from its day and time: the day alone without a time, and empty without a day. */
export function joinEnd(date: string | null, time: string | null): string {
    if (!date) return '';
    return time ? `${date}T${time.slice(0, 5)}` : date;
}

/** A date filter's preset ranges, by the catalog's names. */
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

/** Today's date, `YYYY-MM-DD`, in `timeZone`, as the panel shows dates. */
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

/** The days, `[from, until]`, that `preset` names when today is `today`, a `YYYY-MM-DD` date. */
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
