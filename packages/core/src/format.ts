import { trim, trimEnd } from './whitespace';
import type { DateFormat, DateStyle, NumberFormat } from './contract.gen';

const units: [Intl.RelativeTimeFormatUnit, number][] = [
    ['year', 365 * 24 * 60 * 60],
    ['month', 30 * 24 * 60 * 60],
    ['week', 7 * 24 * 60 * 60],
    ['day', 24 * 60 * 60],
    ['hour', 60 * 60],
    ['minute', 60],
    ['second', 1],
];

export function decimalParts(text: string) {
    const parts = /^([+-]?)(\d*)(?:\.(\d*))?$/.exec(text);
    return parts && (parts[2] || parts[3]) ? parts : null;
}

// Number accepts U+FEFF as whitespace even after the server's trim rule has kept it.
export function plainNumber(text: string): number {
    return text.includes('\ufeff') ? NaN : Number(text);
}

// Keep the digits if JSON would round an integer or lose a decimal place.
export function readDigits(text: string): number | string | null {
    const typed = trim(text);
    if (!typed) return null;
    const number = plainNumber(typed);
    if (!Number.isFinite(number)) return text;
    const unsafe = Number.isInteger(number) && !Number.isSafeInteger(number);
    if (!unsafe && typed.length < 16) return number;
    const parts = decimalParts(typed);
    if (!parts) return unsafe ? text : number;
    const [, sign, integer, decimals = ''] = parts;
    const fraction = decimals.replace(/0+$/, '');
    const whole = integer.replace(/^0+/, '') || '0';
    const digits = (sign === '-' ? '-' : '') + whole + (fraction ? '.' + fraction : '');
    return unsafe || String(number) !== digits ? digits : number;
}

/**
 * A number in `panelLocale`, the page's formatting locale (`panel.formattingLocale`), or in the format's own `locale`, with `decimalPlaces` digits after the
 * separator, or an amount of money in `currency`, as in "€1,234.50", after it is divided by `divideBy`, as an amount in
 * cents is by 100. A `compact` number shows in its short form, as in "1.2K". A decimal column's value may arrive as a
 * string. Null when the value isn't a number. Every number of the panel goes through it, so that a form, a card, a
 * column and a widget write it alike, whatever the viewer's browser.
 */
export function formatNumber(
    value: unknown,
    { decimalPlaces, currency, divideBy, locale, compact }: NumberFormat,
    panelLocale: string,
): string | null {
    const text = typeof value === 'string' ? trim(value) : '';
    const number = typeof value === 'number' ? value : text ? plainNumber(text) : NaN;
    if (!Number.isFinite(number)) return null;
    const digits = decimalPlaces ?? undefined;
    // A decimal's text formats exactly, past the 15 or so significant digits that a number keeps, and so does its
    // division by a power of ten, which only moves its decimal point.
    const exact = text ? (divideBy ? divided(text, divideBy) : text) : null;
    const amount = exact ?? (divideBy ? number / divideBy : number);
    return new Intl.NumberFormat(locale ?? panelLocale, {
        ...(currency ? { style: 'currency', currency } : {}),
        ...(compact ? { notation: 'compact' } : {}),
        minimumFractionDigits: digits,
        maximumFractionDigits: digits,
    }).format(amount as number | Intl.StringNumericLiteral);
}

/** The decimal `text` divided by `divisor` as text, when the divisor is a power of ten, or null. */
function divided(text: string, divisor: number): string | null {
    const places = Math.log10(divisor);
    const match = decimalParts(text);
    if (!Number.isInteger(places) || !match) return null;
    if (places === 0) return text;
    const [, sign, whole, fraction = ''] = match;
    return sign + shifted(whole + fraction, places + fraction.length);
}

export function shifted(text: string, places: number): string {
    if (places === 0) return text;
    const digits = text.padStart(places + 1, '0');
    return digits.slice(0, -places) + '.' + digits.slice(-places);
}

/** A moment as text in a date format, its machine-readable form for `<time dateTime>`, and its full form. */
export type FormattedDate = { text: string; machine: string; full: string };

/**
 * Where and how a date shows: in the BCP 47 `locale`, or else the browser's; in the IANA `timeZone`, or else the
 * browser's; its date and its time at the lengths of `dateStyle`, medium unless told otherwise, and `timeStyle`, short
 * unless told otherwise; and how long ago from `now`.
 */
export type DateOptions = {
    locale?: string;
    timeZone?: string;
    now?: number;
    dateStyle?: DateStyle;
    timeStyle?: DateStyle;
};

/**
 * A timestamp, a calendar date such as `2026-03-04`, or a wall time such as `2026-03-04T09:30:00`, in `format`, in
 * `locale`. Pass the page's formatting locale, `panel.formattingLocale`, and its time zone, `panel.timezone`, the
 * panel's, a column's own or the user's, so that a host's component shows a moment as the panel's columns do. Null when
 * the text isn't one.
 */
export function formatDate(
    format: DateFormat,
    text: string,
    { locale, timeZone, now = Date.now(), dateStyle = 'medium', timeStyle = 'short' }: DateOptions = {},
): FormattedDate | null {
    // A calendar date and a wall time have no time zone: they show the day and the time they name, which they hold as
    // UTC and show in UTC, whatever the browser's zone and the panel's.
    const calendar = /^\d{4}-\d{2}-\d{2}$/.test(text);
    const wall = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(text);
    const date = new Date(wall ? `${text}Z` : text);
    if (Number.isNaN(date.getTime())) return null;
    const zone = { timeZone: calendar || wall ? 'UTC' : timeZone };
    const styles = {
        date: { dateStyle },
        dateTime: { dateStyle, timeStyle },
        time: { timeStyle },
    } satisfies Record<Exclude<DateFormat, 'since'>, Intl.DateTimeFormatOptions>;
    const full = date.toLocaleString(locale, {
        ...(calendar ? { dateStyle: 'medium' } : { dateStyle: 'medium', timeStyle: 'short' }),
        ...zone,
    });
    const machine = calendar || wall ? text : date.toISOString();
    if (format === 'since') return { text: since(wall ? inZone(date, timeZone) : date, now, locale), machine, full };
    return { text: date.toLocaleString(locale, { ...styles[format], ...zone }), machine, full };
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

/** "3 days ago" or "in 2 hours", in the largest unit that fits, in `locale`. */
function since(date: Date, now: number, locale?: string) {
    const seconds = Math.round((date.getTime() - now) / 1000);
    const [unit, size] = units.find(([, size]) => Math.abs(seconds) >= size) ?? units[units.length - 1];
    return new Intl.RelativeTimeFormat(locale, { numeric: 'auto' }).format(Math.round(seconds / size), unit);
}

/**
 * The first `count` words of `text`, followed by an ellipsis when it has more, and whether it was cut. Words are what
 * the viewer's locale segments, so text without spaces between its words cuts too.
 */
export function limitWords(text: string, count: number): { text: string; cut: boolean } {
    const segments = new Intl.Segmenter(undefined, { granularity: 'word' }).segment(text);
    let words = 0;
    for (const segment of segments) {
        if (!segment.isWordLike) continue;
        if (words === count) return { text: `${trimEnd(text.slice(0, segment.index))}…`, cut: true };
        words += 1;
    }
    return { text, cut: false };
}

/** The items of `text`, split at each `separator`, without the spaces around them, and without empty items. */
export function splitList(text: string, separator: string): string[] {
    return text
        .split(separator)
        .map(trim)
        .filter((item) => item !== '');
}
