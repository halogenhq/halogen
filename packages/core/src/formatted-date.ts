import type { DateFormat, DateStyle } from './contract.gen';

// Past it, `since` writes the day: a month says too little, and two moments of one day may round to different ones.
const SINCE_LIMIT = 30 * 24 * 60 * 60 * 1000;

const units: [Intl.RelativeTimeFormatUnit, number][] = [
    ['week', 7 * 24 * 60 * 60],
    ['day', 24 * 60 * 60],
    ['hour', 60 * 60],
    ['minute', 60],
    ['second', 1],
];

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
    if (format === 'since') {
        const at = wall ? inZone(date, timeZone) : date;
        const day = Math.abs(at.getTime() - now) > SINCE_LIMIT ? formatDay(value, { locale, timeZone, now }) : null;
        return { text: day?.text ?? since(at, now, locale), machine, full };
    }
    return { text: date.toLocaleString(locale, { ...styles[format], ...zone }), machine, full };
}

// The day of a date or a moment, for a place with no room for more: its year only when it isn't this one.
export function formatDay(
    value: string,
    { locale, timeZone, now = Date.now() }: Pick<DateOptions, 'locale' | 'timeZone' | 'now'>,
): FormattedDate | null {
    const date = formatDate(value, { format: 'date', locale, timeZone, now });
    if (!date || !/^\d{4}-/.test(date.machine)) return null;
    // A calendar date and a wall time name their own day, which they hold as UTC.
    const isNamed = !date.machine.endsWith('Z');
    const zone = { timeZone: isNamed ? 'UTC' : timeZone };
    const at = new Date(isNamed && date.machine.length > 10 ? `${date.machine}Z` : date.machine);
    const year = new Intl.DateTimeFormat('en', { year: 'numeric', ...zone });
    const isThisYear = year.format(at) === new Intl.DateTimeFormat('en', { year: 'numeric', timeZone }).format(now);
    const text = isThisYear ? at.toLocaleDateString(locale, { month: 'short', day: 'numeric', ...zone }) : date.text;
    return { ...date, text };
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
