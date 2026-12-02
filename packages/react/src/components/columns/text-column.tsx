import { CopyIcon } from 'lucide-react';
import type { CSSProperties, ReactNode } from 'react';
import { toast } from '@/lib/toast';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { badgeColor, forValue, textColor } from '@/components/columns/color';
import { isBlank, Placeholder } from '@/components/columns/placeholder';
import { Icon } from '@/components/icon';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { formatDate, formatNumber } from '@/lib/format';
import { useTranslator, type Translator } from '@/lib/i18n';
import type { TextColumn } from '@/types';

/**
 * The value as text: its `labels[value]`, a number or an amount of money with `numeric`, or a timestamp in the
 * viewer's locale and time zone with `format`, between `prefix` and `suffix`. A list shows its items separated by
 * commas, or one per line with `list`, the first `limitList` of them. A `badge` shows each in a badge, and
 * `colors[value]` or `color` (gray by default) colors it. `limit` cuts the text with the whole text on hover, and
 * `wrap` and `lineClamp` let it run onto more lines. A missing value shows `default` as any other, or else the
 * `placeholder`. `icon` leads the value, the record's `description` attribute follows it, `tooltip` shows on hover,
 * and `copyable` adds a copy button.
 */
export function TextColumnCell({ column, value, record }: ColumnCellProps<TextColumn>) {
    const t = useTranslator();
    const state = isBlank(value) ? column.default : value;
    if (isBlank(state)) return <Placeholder text={column.placeholder} />;
    const items = Array.isArray(state) ? state : [state];
    const shown = column.limitList ? items.slice(0, column.limitList) : items;
    const more = items.length - shown.length;
    const description = column.description ? record[column.description] : undefined;
    const clamp: CSSProperties | undefined = column.lineClamp
        ? { display: '-webkit-box', WebkitBoxOrient: 'vertical', WebkitLineClamp: column.lineClamp, overflow: 'hidden' }
        : undefined;

    // Wrapped text flows as lines, which `lineClamp` counts, rather than as a row of boxes.
    const layout = column.list
        ? 'flex flex-col items-start gap-1'
        : column.wrap
          ? 'block whitespace-normal break-words'
          : 'inline-flex flex-wrap items-center gap-1';
    let content: ReactNode = (
        <span className={layout} style={column.wrap ? clamp : undefined}>
            {shown.map((item, index) => (
                <Item key={index} column={column} item={item} last={column.list || index === shown.length - 1} />
            ))}
            {more > 0 && <span className="text-muted-foreground">{t('table.list.more', { count: more })}</span>}
        </span>
    );
    if (column.tooltip) {
        content = (
            <Tooltip>
                <TooltipTrigger render={<span />}>{content}</TooltipTrigger>
                <TooltipContent>{column.tooltip}</TooltipContent>
            </Tooltip>
        );
    }

    return (
        <span className="inline-flex items-center gap-1.5">
            {column.icon && <Icon name={column.icon} className="size-4 shrink-0 text-muted-foreground" aria-hidden />}
            <span className="inline-flex flex-col">
                {content}
                {!isBlank(description) && (
                    <span className="text-xs whitespace-normal text-muted-foreground">{text(description)}</span>
                )}
            </span>
            {column.copyable && (
                <Button
                    variant="ghost"
                    size="icon-xs"
                    aria-label={t('table.copy', { label: column.label })}
                    onClick={() => copy(items.map(text).join(', '), t)}
                >
                    <CopyIcon />
                </Button>
            )}
        </span>
    );
}

type ItemProps = { column: TextColumn; item: unknown; last: boolean };

/** One value: in its badge, or colored text followed by a comma when it isn't the last of a list. */
function Item({ column, item, last }: ItemProps) {
    const tone = forValue(column.colors, item)?.color ?? column.color ?? undefined;
    const content = (
        <>
            {column.prefix}
            {formatted(column, item)}
            {column.suffix}
        </>
    );
    if (column.badge) return <Badge className={badgeColor(tone ?? 'gray')}>{content}</Badge>;
    return (
        <span className={tone && textColor(tone)}>
            {content}
            {!last && ', '}
        </span>
    );
}

/** The value as its label, number, date or text, which `limit` cuts. */
function formatted(column: TextColumn, item: unknown): ReactNode {
    const label = forValue(column.labels, item)?.label;
    if (label !== undefined) return <Cut text={label} limit={column.limit} />;
    const number = column.numeric && formatNumber(item, column.numeric);
    if (number) return number;
    const date = column.format && typeof item === 'string' ? formatDate(column.format, item) : null;
    if (date) {
        return (
            <time dateTime={date.machine} title={column.format === 'dateTime' ? undefined : date.full}>
                {date.text}
            </time>
        );
    }
    return <Cut text={text(item)} limit={column.limit} />;
}

function text(value: unknown) {
    return typeof value === 'object' ? JSON.stringify(value) : String(value);
}

function Cut({ text, limit }: { text: string; limit?: number | null }) {
    const characters = Array.from(text);
    if (!limit || characters.length <= limit) return text;
    return <span title={text}>{`${characters.slice(0, limit).join('').trimEnd()}…`}</span>;
}

async function copy(text: string, t: Translator) {
    try {
        await navigator.clipboard.writeText(text);
        void toast({ status: 'success', title: t('table.copied') });
    } catch {
        void toast({ status: 'danger', title: t('table.copy_failed') });
    }
}
