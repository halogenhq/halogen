import { usePage } from '@inertiajs/react';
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

/** Where a date shows: in the IANA `timeZone`, or else the browser's, and how long ago from `now`. */
export type DateOptions = { timeZone?: string; now?: number };

/**
 * A timestamp, or a calendar date such as `2026-03-04`, in `format`, in the viewer's locale and in `timeZone`, which
 * is the panel's that `useTimeZone` gives. Null when the text isn't one.
 */
export function formatDate(
    format: DateFormat,
    text: string,
    { timeZone, now = Date.now() }: DateOptions = {},
): FormattedDate | null {
    // A calendar date has no time zone: show it as the day it names, not as midnight UTC moved to another zone.
    const calendar = /^\d{4}-\d{2}-\d{2}$/.test(text);
    const date = new Date(text);
    if (Number.isNaN(date.getTime())) return null;
    const zone = { timeZone: calendar ? 'UTC' : timeZone };
    const full = date.toLocaleString(undefined, { ...(calendar ? dateFormats.date : dateFormats.dateTime), ...zone });
    const machine = calendar ? text : date.toISOString();
    if (format === 'since') return { text: since(date, now), machine, full };
    return { text: date.toLocaleString(undefined, { ...dateFormats[format], ...zone }), machine, full };
}

/**
 * The IANA time zone that the panel shows dates in, its own or the user's, whatever the browser's. Pass it to
 * `formatDate`, so that a host's component shows a moment as the panel's columns do.
 */
export function useTimeZone(): string {
    return usePage().props.panel.timezone;
}

/** "3 days ago" or "in 2 hours", in the largest unit that fits. */
function since(date: Date, now: number) {
    const seconds = Math.round((date.getTime() - now) / 1000);
    const [unit, size] = units.find(([, size]) => Math.abs(seconds) >= size) ?? units[units.length - 1];
    return new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' }).format(Math.round(seconds / size), unit);
}
