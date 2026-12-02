import type { ColumnCellProps } from '@/components/columns/column-cell';
import { isBlank, Placeholder } from '@/components/columns/placeholder';

const formats = {
    date: { dateStyle: 'medium' },
    dateTime: { dateStyle: 'medium', timeStyle: 'short' },
    time: { timeStyle: 'short' },
} satisfies Record<string, Intl.DateTimeFormatOptions>;

const units: [Intl.RelativeTimeFormatUnit, number][] = [
    ['year', 365 * 24 * 60 * 60],
    ['month', 30 * 24 * 60 * 60],
    ['week', 7 * 24 * 60 * 60],
    ['day', 24 * 60 * 60],
    ['hour', 60 * 60],
    ['minute', 60],
    ['second', 1],
];

/** A timestamp in the viewer's locale and time zone, as `format` says: `date`, `dateTime` (the default), `time` or `since`. */
export function DateColumnCell({ column, value }: ColumnCellProps) {
    if (isBlank(value)) return <Placeholder />;
    const date = new Date(String(value));
    if (Number.isNaN(date.getTime())) return <span>{String(value)}</span>;
    const full = date.toLocaleString(undefined, formats.dateTime);

    if (column.format === 'since') {
        return (
            <time dateTime={date.toISOString()} title={full}>
                {since(date)}
            </time>
        );
    }

    const format =
        typeof column.format === 'string' && Object.hasOwn(formats, column.format) ? column.format : 'dateTime';
    return (
        <time dateTime={date.toISOString()} title={format === 'dateTime' ? undefined : full}>
            {date.toLocaleString(undefined, formats[format as keyof typeof formats])}
        </time>
    );
}

/** "3 days ago" or "in 2 hours", in the largest unit that fits. */
function since(date: Date) {
    const seconds = Math.round((date.getTime() - Date.now()) / 1000);
    const [unit, size] = units.find(([, size]) => Math.abs(seconds) >= size) ?? units[units.length - 1];
    return new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' }).format(Math.round(seconds / size), unit);
}
