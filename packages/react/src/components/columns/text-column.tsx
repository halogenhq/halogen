import { CopyIcon } from 'lucide-react';
import { toast } from '@/lib/toast';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { badgeColor, forValue, textColor } from '@/components/columns/color';
import { isBlank, Placeholder } from '@/components/columns/placeholder';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { useTranslator, type Translator } from '@/lib/i18n';
import type { DateFormat, TextColumn } from '@/types';

const formats = {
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
 * The value as text, or as a timestamp in the viewer's locale and time zone when `format` is set. A `badge`
 * shows it in a badge, `colors[value]` or `color` (gray by default) colors it, `limit` cuts it with the whole
 * text on hover, and `copyable` adds a copy button.
 */
export function TextColumnCell({ column, value }: ColumnCellProps<TextColumn>) {
    const t = useTranslator();
    if (isBlank(value)) return <Placeholder />;
    const text = typeof value === 'object' ? JSON.stringify(value) : String(value);
    const tone = forValue(column.colors, value)?.color ?? column.color ?? undefined;
    const content = (column.format && formatted(column.format, text)) || <Cut text={text} limit={column.limit} />;

    return (
        <span className="inline-flex items-center gap-1">
            {column.badge ? (
                <Badge className={badgeColor(tone ?? 'gray')}>{content}</Badge>
            ) : (
                <span className={tone && textColor(tone)}>{content}</span>
            )}
            {column.copyable && (
                <Button
                    variant="ghost"
                    size="icon-xs"
                    aria-label={t('table.copy', { label: column.label })}
                    onClick={() => copy(text, t)}
                >
                    <CopyIcon />
                </Button>
            )}
        </span>
    );
}

function Cut({ text, limit }: { text: string; limit?: number | null }) {
    const characters = Array.from(text);
    if (!limit || characters.length <= limit) return text;
    return <span title={text}>{`${characters.slice(0, limit).join('').trimEnd()}…`}</span>;
}

/** A timestamp, or a calendar date such as `2026-03-04`, in `format`; nothing when the text isn't one. */
function formatted(format: DateFormat, text: string) {
    // A calendar date has no time zone: show it as the day it names, not as midnight UTC moved to the viewer's zone.
    const calendar = /^\d{4}-\d{2}-\d{2}$/.test(text);
    const date = new Date(text);
    if (Number.isNaN(date.getTime())) return null;
    const zone = calendar ? { timeZone: 'UTC' } : {};
    const full = date.toLocaleString(undefined, { ...(calendar ? formats.date : formats.dateTime), ...zone });
    const machine = calendar ? text : date.toISOString();

    if (format === 'since') {
        return (
            <time dateTime={machine} title={full}>
                {since(date)}
            </time>
        );
    }
    return (
        <time dateTime={machine} title={format === 'dateTime' ? undefined : full}>
            {date.toLocaleString(undefined, { ...formats[format], ...zone })}
        </time>
    );
}

/** "3 days ago" or "in 2 hours", in the largest unit that fits. */
function since(date: Date) {
    const seconds = Math.round((date.getTime() - Date.now()) / 1000);
    const [unit, size] = units.find(([, size]) => Math.abs(seconds) >= size) ?? units[units.length - 1];
    return new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' }).format(Math.round(seconds / size), unit);
}

async function copy(text: string, t: Translator) {
    try {
        await navigator.clipboard.writeText(text);
        void toast({ status: 'success', title: t('table.copied') });
    } catch {
        void toast({ status: 'danger', title: t('table.copy_failed') });
    }
}
