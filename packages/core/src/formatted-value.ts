import { formatDate } from './formatted-date';
import { replacePlaceholders } from './i18n';
import type { FormattedValue, ValueFormat } from './contract.gen';

export type ValueOptions = { locale: string; timeZone?: string; now?: number };

const byteUnits = ['byte', 'kilobyte', 'megabyte', 'gigabyte', 'terabyte', 'petabyte'] as const;

const durationUnits = [
    ['day', 24 * 60 * 60],
    ['hour', 60 * 60],
    ['minute', 60],
    ['second', 1],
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

// In the largest unit of 1,000 that keeps it at one or more, as in "1.2 GB". Bytes are written out, since the short form
// has no plural.
/** @internal */
export function formatBytes(bytes: number, locale: string) {
    const power = bytes < 1 ? 0 : Math.min(Math.floor(Math.log10(bytes) / 3), byteUnits.length - 1);
    return new Intl.NumberFormat(locale, {
        style: 'unit',
        unit: byteUnits[power],
        unitDisplay: power === 0 ? 'long' : 'short',
        maximumFractionDigits: power === 0 ? 0 : 1,
    }).format(bytes / 1000 ** power);
}

// In its largest unit and the one below it, as in "2 hr, 5 min", or in milliseconds under a second. `Intl.DurationFormat`
// would write the same, but the oldest browsers that a panel supports have none. No line breaks between a number and its
// unit.
function formatDuration(seconds: number, locale: string) {
    const write = (count: number, unit: string) =>
        new Intl.NumberFormat(locale, { style: 'unit', unit, unitDisplay: 'short' })
            .format(count)
            .replaceAll(' ', '\u00a0');
    if (seconds < 1) {
        const milliseconds = Math.round(seconds * 1000);
        return milliseconds > 0 ? write(milliseconds, 'millisecond') : write(0, 'second');
    }
    let left = Math.floor(seconds);
    const parts = durationUnits.map(([unit, size]) => {
        const count = Math.floor(left / size);
        left -= count * size;
        return [unit, count] as const;
    });
    const largest = parts.findIndex(([, count]) => count > 0);
    const shown = parts.slice(largest, largest + 2).filter(([, count]) => count > 0);
    return new Intl.ListFormat(locale, { type: 'unit', style: 'short' }).format(
        shown.map(([unit, count]) => write(count, unit)),
    );
}
