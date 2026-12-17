import { trim, trimEnd } from './whitespace';
import { replacePlaceholders } from './i18n';
import type { DateFormat, DateStyle, FormattedValue, NumberFormat, ValueFormat } from './contract.gen';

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

// `locale` is the page's formatting locale (`panel.formattingLocale`), or the format's own, so that a form, a card, a
// column and a widget write a number alike, whatever the viewer's browser. A decimal column's value may arrive as a
// string. Null when the value isn't a number.
export function formatNumber(
    value: unknown,
    { decimalPlaces, currency, divideBy, locale, compact }: NumberFormat & { locale: string },
): string | null {
    const text = typeof value === 'string' ? trim(value) : '';
    const number = typeof value === 'number' ? value : text ? plainNumber(text) : NaN;
    if (!Number.isFinite(number)) return null;
    const digits = decimalPlaces ?? undefined;
    // A decimal's text formats exactly, past the 15 or so significant digits that a number keeps, and so does its
    // division by a power of ten, which only moves its decimal point.
    const exact = text ? (divideBy ? divided(text, divideBy) : text) : null;
    const amount = exact ?? (divideBy ? number / divideBy : number);
    return new Intl.NumberFormat(locale, {
        ...(currency ? { style: 'currency', currency } : {}),
        ...(compact ? { notation: 'compact' } : {}),
        minimumFractionDigits: digits,
        maximumFractionDigits: digits,
    }).format(amount as number | Intl.StringNumericLiteral);
}

// The decimal `text` divided by `divisor`, when the divisor is a power of ten, or null.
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

// `machine` is for `<time dateTime>`, and `full` for its title.
export type FormattedDate = { text: string; machine: string; full: string };

// The locale and the time zone default to the browser's: pass `panel.formattingLocale` and `panel.timezone` to write a
// moment as the panel's columns do.
export type DateOptions = {
    format: DateFormat;
    locale?: string;
    timeZone?: string;
    now?: number;
    dateStyle?: DateStyle;
    timeStyle?: DateStyle;
};

// `value` is a timestamp, a calendar date such as `2026-03-04` or a wall time such as `2026-03-04T09:30:00`. Null when it
// is none of them.
export function formatDate(
    value: string,
    { format, locale, timeZone, now = Date.now(), dateStyle = 'medium', timeStyle = 'short' }: DateOptions,
): FormattedDate | null {
    // A calendar date and a wall time have no time zone: they show the day and the time they name, which they hold as
    // UTC and show in UTC, whatever the browser's zone and the panel's.
    const calendar = /^\d{4}-\d{2}-\d{2}$/.test(value);
    const wall = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(value);
    const date = new Date(wall ? `${value}Z` : value);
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
    const machine = calendar || wall ? value : date.toISOString();
    if (format === 'since') return { text: since(wall ? inZone(date, timeZone) : date, now, locale), machine, full };
    return { text: date.toLocaleString(locale, { ...styles[format], ...zone }), machine, full };
}

// The moment when the clocks of `timeZone`, or else the browser's, show the wall time that `wall` holds as UTC.
function inZone(wall: Date, timeZone?: string): Date {
    const name = new Intl.DateTimeFormat('en-US', { timeZone, timeZoneName: 'longOffset' })
        .formatToParts(wall)
        .find((part) => part.type === 'timeZoneName')?.value;
    const [, sign, hours, minutes] = /^GMT([+-])(\d{2}):(\d{2})$/.exec(name ?? '') ?? [];
    const offset = sign ? (sign === '+' ? 1 : -1) * (Number(hours) * 60 + Number(minutes)) : 0;
    return new Date(wall.getTime() - offset * 60_000);
}

// In the largest unit that fits, such as "3 days ago" or "in 2 hours".
function since(date: Date, now: number, locale?: string) {
    const seconds = Math.round((date.getTime() - now) / 1000);
    const [unit, size] = units.find(([, size]) => Math.abs(seconds) >= size) ?? units[units.length - 1];
    return new Intl.RelativeTimeFormat(locale, { numeric: 'auto' }).format(Math.round(seconds / size), unit);
}

export type ValueOptions = { locale: string; timeZone?: string; now?: number };

const byteUnits = ['byte', 'kilobyte', 'megabyte', 'gigabyte', 'terabyte', 'petabyte'] as const;

const durationUnits = [
    ['days', 24 * 60 * 60],
    ['hours', 60 * 60],
    ['minutes', 60],
    ['seconds', 1],
] as const;

// A moment, a size or a length of time as a stat sends it, in `locale` and a moment in `timeZone`. Null when the value
// isn't of its format's kind.
export function formatValue(
    value: unknown,
    format: ValueFormat,
    { locale, timeZone, now }: ValueOptions,
): string | null {
    if (format.type === 'moment')
        return typeof value === 'string'
            ? (formatDate(value, { format: format.format, locale, timeZone, now })?.text ?? null)
            : null;
    if (typeof value !== 'number' || !Number.isFinite(value) || value < 0) return null;
    return format.type === 'bytes' ? formatBytes(value, locale) : formatDuration(value, locale);
}

// `text` with each `:name` that `values` has written in its place, in one pass, as a message's replacements are.
export function replaceValues(text: string, values: Record<string, FormattedValue> | undefined, options: ValueOptions) {
    if (!values) return text;
    const written = Object.entries(values).flatMap(([name, { value, format }]) => {
        const formatted = formatValue(value, format, options);
        return formatted === null ? [] : [[name, formatted] as const];
    });
    return replacePlaceholders(text, Object.fromEntries(written));
}

// In the largest unit of 1,000 that keeps it at one or more, as in "1.2 GB".
function formatBytes(bytes: number, locale: string) {
    const power = bytes < 1 ? 0 : Math.min(Math.floor(Math.log10(bytes) / 3), byteUnits.length - 1);
    return new Intl.NumberFormat(locale, {
        style: 'unit',
        unit: byteUnits[power],
        maximumFractionDigits: power === 0 ? 0 : 1,
    }).format(bytes / 1000 ** power);
}

// In its largest unit and the one below it, as in "2 hr, 5 min", or in milliseconds under a second.
function formatDuration(seconds: number, locale: string) {
    const format = new Intl.DurationFormat(locale, { style: 'short' });
    if (seconds < 1) {
        const milliseconds = Math.round(seconds * 1000);
        return milliseconds > 0
            ? format.format({ milliseconds })
            : new Intl.DurationFormat(locale, { style: 'short', secondsDisplay: 'always' }).format({ seconds: 0 });
    }
    let left = Math.floor(seconds);
    const parts = durationUnits.map(([unit, size]) => {
        const count = Math.floor(left / size);
        left -= count * size;
        return [unit, count] as const;
    });
    const largest = parts.findIndex(([, count]) => count > 0);
    const shown: Partial<Record<Intl.DurationFormatUnit, number>> = {};
    for (const [unit, count] of parts.slice(largest, largest + 2)) shown[unit] = count;
    return format.format(shown);
}

// Words are what the viewer's locale segments, so text without spaces between its words cuts too.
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

export function splitList(text: string, separator: string): string[] {
    return text
        .split(separator)
        .map(trim)
        .filter((item) => item !== '');
}
