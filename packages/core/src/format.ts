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

// `value` is a timestamp, a calendar date such as `2026-03-04`, a wall time such as `2026-03-04T09:30:00` or a time of day
// such as `18:30:00`. Null when it is none of them.
export function formatDate(
    value: string,
    { format, locale, timeZone, now = Date.now(), dateStyle = 'medium', timeStyle = 'short' }: DateOptions,
): FormattedDate | null {
    // A calendar date, a wall time and a time of day have no time zone: they show the day and the time they name, which
    // they hold as UTC and show in UTC, whatever the browser's zone and the panel's.
    const calendar = /^\d{4}-\d{2}-\d{2}$/.test(value);
    const wall = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(value);
    const clock = /^\d{2}:\d{2}(:\d{2}(\.\d+)?)?$/.test(value);
    const date = new Date(clock ? `1970-01-01T${value}Z` : wall ? `${value}Z` : value);
    if (Number.isNaN(date.getTime())) return null;
    const zone = { timeZone: calendar || wall || clock ? 'UTC' : timeZone };
    // A time of day has no date to show or count from, and no zone that a long style would name, so every format writes
    // its time, with seconds from a medium style on.
    if (clock) {
        const style = timeStyle === 'short' ? 'short' : 'medium';
        const full = date.toLocaleTimeString(locale, { timeStyle: 'short', ...zone });
        return { text: date.toLocaleTimeString(locale, { timeStyle: style, ...zone }), machine: value, full };
    }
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

// A size that a field sets in kilobytes, as the locale writes it: 512 kB, or 2 MB from 1024 up.
export function formatKilobytes(kilobytes: number, locale: string): string {
    const megabytes = kilobytes >= 1024;
    return new Intl.NumberFormat(locale, {
        style: 'unit',
        unit: megabytes ? 'megabyte' : 'kilobyte',
        maximumFractionDigits: 1,
    }).format(megabytes ? kilobytes / 1024 : kilobytes);
}
