import type { DateFormat, NumberFormat } from '@/types';

const dateFormats = {
    date: { dateStyle: 'medium' },
    dateTime: { dateStyle: 'medium', timeStyle: 'short' },
    time: { timeStyle: 'short' },
} satisfies Record<Exclude<DateFormat, 'since'>, Intl.DateTimeFormatOptions>;

const units: [Intl.RelativeTimeFormatUnit, number][] = [
    ['year', 365 * 24 * 60 * 60],
    ['month', 30 * 24 * 60 * 60],
    ['week', 7 * 24 * 60 * 60],
    ['day', 24 * 60 * 60],
    ['hour', 60 * 60],
    ['minute', 60],
    ['second', 1],
];

/**
 * A number in the viewer's locale with `decimalPlaces` digits after the separator, or an amount of money in
 * `currency`, as in "€1,234.50". A decimal column's value may arrive as a string. Null when the value isn't a number.
 */
export function formatNumber(value: unknown, { decimalPlaces, currency }: NumberFormat): string | null {
    const text = typeof value === 'string' ? value.trim() : '';
    const number = typeof value === 'number' ? value : text ? Number(text) : NaN;
    if (!Number.isFinite(number)) return null;
    const digits = decimalPlaces ?? undefined;
    // A decimal's text formats exactly, past the 15 or so significant digits that a number keeps.
    return new Intl.NumberFormat(undefined, {
        ...(currency ? { style: 'currency', currency } : {}),
        minimumFractionDigits: digits,
        maximumFractionDigits: digits,
    }).format(text ? (text as Intl.StringNumericLiteral) : number);
}

/** A moment as text in a date format, its machine-readable form for `<time dateTime>`, and its full form. */
export type FormattedDate = { text: string; machine: string; full: string };

/**
 * A timestamp, or a calendar date such as `2026-03-04`, in `format`, in the viewer's locale and time zone. Null when
 * the text isn't one.
 */
export function formatDate(format: DateFormat, text: string, now = Date.now()): FormattedDate | null {
    // A calendar date has no time zone: show it as the day it names, not as midnight UTC moved to the viewer's zone.
    const calendar = /^\d{4}-\d{2}-\d{2}$/.test(text);
    const date = new Date(text);
    if (Number.isNaN(date.getTime())) return null;
    const zone = calendar ? { timeZone: 'UTC' } : {};
    const full = date.toLocaleString(undefined, { ...(calendar ? dateFormats.date : dateFormats.dateTime), ...zone });
    const machine = calendar ? text : date.toISOString();
    if (format === 'since') return { text: since(date, now), machine, full };
    return { text: date.toLocaleString(undefined, { ...dateFormats[format], ...zone }), machine, full };
}

/** "3 days ago" or "in 2 hours", in the largest unit that fits. */
function since(date: Date, now: number) {
    const seconds = Math.round((date.getTime() - now) / 1000);
    const [unit, size] = units.find(([, size]) => Math.abs(seconds) >= size) ?? units[units.length - 1];
    return new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' }).format(Math.round(seconds / size), unit);
}
