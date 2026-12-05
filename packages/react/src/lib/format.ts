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
 * A timestamp, a calendar date such as `2026-03-04`, or a wall time such as `2026-03-04T09:30:00`, in `format`, in the
 * viewer's locale. A timestamp shows in `timeZone`, which is the panel's that `useTimeZone` gives. Null when the text
 * isn't one.
 */
export function formatDate(
    format: DateFormat,
    text: string,
    { timeZone, now = Date.now() }: DateOptions = {},
): FormattedDate | null {
    // A calendar date and a wall time have no time zone: they show the day and the time they name, which they hold as
    // UTC and show in UTC, whatever the browser's zone and the panel's.
    const calendar = /^\d{4}-\d{2}-\d{2}$/.test(text);
    const wall = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(text);
    const date = new Date(wall ? `${text}Z` : text);
    if (Number.isNaN(date.getTime())) return null;
    const zone = { timeZone: calendar || wall ? 'UTC' : timeZone };
    const full = date.toLocaleString(undefined, { ...(calendar ? dateFormats.date : dateFormats.dateTime), ...zone });
    const machine = calendar || wall ? text : date.toISOString();
    if (format === 'since') return { text: since(wall ? inZone(date, timeZone) : date, now), machine, full };
    return { text: date.toLocaleString(undefined, { ...dateFormats[format], ...zone }), machine, full };
}

/**
 * The moment when the clocks of `timeZone`, or else the browser's, show the wall time that `wall` holds as UTC: how
 * long ago a wall time was is how long ago it was there.
 */
function inZone(wall: Date, timeZone?: string): Date {
    const name = new Intl.DateTimeFormat('en-US', { timeZone, timeZoneName: 'longOffset' })
        .formatToParts(wall)
        .find((part) => part.type === 'timeZoneName')?.value;
    const [, sign, hours, minutes] = /^GMT([+-])(\d{2}):(\d{2})$/.exec(name ?? '') ?? [];
    const offset = sign ? (sign === '+' ? 1 : -1) * (Number(hours) * 60 + Number(minutes)) : 0;
    return new Date(wall.getTime() - offset * 60_000);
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
