import { formatDate, formatNumber, type TextColumn, type Translator } from '@halogenhq/core';
import { CopyIcon } from 'lucide-react';
import type { CSSProperties, ReactNode } from 'react';
import type { ColumnCellProps, RowLinkWrapper } from '@/components/columns/column-cell';
import { badgeColor, forValue, textColor } from '@/components/columns/color';
import { isBlank, Placeholder } from '@/components/columns/placeholder';
import { Icon } from '@/components/icon';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { toast } from '@/lib/toast';

/**
 * The value as text: its `labels[value]`, a boolean as yes or no in the viewer's language, a number or an amount of
 * money with `numeric`, or a timestamp in the viewer's locale and the panel's time zone with `format`, between `prefix`
 * and `suffix`. A list shows its items separated by commas, or one per line with `list`, the first `limitList` of them.
 * A `badge` shows each in a badge, and `colors[value]` or `color` (gray by default) colors it. `limit` cuts the text
 * with the whole text on hover, and `wrap` and `lineClamp` let it run onto more lines. A missing value shows `default`
 * as any other, or else the `placeholder`. `icon` leads the value, the record's `description` attribute follows it,
 * `tooltip` shows on hover or focus of a button around the value, which keeps the cell from holding its row's link, and
 * `copyable` adds a copy button. `link` wraps the value, or the placeholder, in the row's link, which the value names.
 */
export function TextColumnCell({
    column,
    value,
    record,
    link = (content) => content,
}: ColumnCellProps<TextColumn> & { link?: RowLinkWrapper }) {
    const t = useTranslator();
    const state = isBlank(value) ? column.default : value;
    if (isBlank(state)) return link(<Placeholder text={column.placeholder} />);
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
                <TextItem key={index} format={column} item={item} last={column.list || index === shown.length - 1} />
            ))}
            {more > 0 && <span className="text-muted-foreground">{t('table.list.more', { count: more })}</span>}
        </span>
    );
    if (column.tooltip) {
        content = (
            <Tooltip>
                <TooltipTrigger className="cursor-default text-start">{content}</TooltipTrigger>
                <TooltipContent>{column.tooltip}</TooltipContent>
            </Tooltip>
        );
    }

    return (
        <span className="inline-flex items-center gap-1.5">
            {column.icon && <Icon name={column.icon} className="size-4 shrink-0 text-muted-foreground" aria-hidden />}
            <span className="inline-flex flex-col">
                {link(content)}
                {!isBlank(description) && (
                    <span className="text-xs whitespace-normal text-muted-foreground">{valueText(description)}</span>
                )}
            </span>
            {column.copyable && (
                <Button
                    variant="ghost"
                    size="icon-xs"
                    aria-label={t('table.copy', { label: column.label })}
                    onClick={() => copyText(items.map(valueText).join(', '), t)}
                >
                    <CopyIcon />
                </Button>
            )}
        </span>
    );
}

/** How a text column or a text entry shows each of its values. */
export type TextFormat = Pick<
    TextColumn,
    'badge' | 'color' | 'colors' | 'labels' | 'format' | 'numeric' | 'prefix' | 'suffix' | 'limit'
>;

type ItemProps = { format: TextFormat; item: unknown; last: boolean };

/** One value: in its badge, or colored text followed by a comma when it isn't the last of a list. */
export function TextItem({ format, item, last }: ItemProps) {
    const t = useTranslator();
    const timeZone = useTimeZone();
    const tone = forValue(format.colors, item)?.color ?? format.color ?? undefined;
    const content = (
        <>
            {format.prefix}
            {formatted(format, item, timeZone, t)}
            {format.suffix}
        </>
    );
    if (format.badge) return <Badge className={badgeColor(tone ?? 'gray')}>{content}</Badge>;
    return (
        <span className={tone && textColor(tone)}>
            {content}
            {!last && ', '}
        </span>
    );
}

/** The value as its label, yes or no, number, date in `timeZone` or text, which `limit` cuts. */
function formatted(options: TextFormat, item: unknown, timeZone: string, t: Translator): ReactNode {
    const label = forValue(options.labels, item)?.label;
    if (label !== undefined) return <Cut text={label} limit={options.limit} />;
    if (typeof item === 'boolean') return t(item ? 'values.true' : 'values.false');
    const number = options.numeric && formatNumber(item, options.numeric);
    if (number) return number;
    const date = options.format && typeof item === 'string' ? formatDate(options.format, item, { timeZone }) : null;
    if (date) {
        return (
            <time dateTime={date.machine} title={options.format === 'dateTime' ? undefined : date.full}>
                {date.text}
            </time>
        );
    }
    return <Cut text={valueText(item)} limit={options.limit} />;
}

/** A value as text, or as JSON when it is an object. */
export function valueText(value: unknown) {
    return typeof value === 'object' ? JSON.stringify(value) : String(value);
}

function Cut({ text, limit }: { text: string; limit?: number | null }) {
    const characters = Array.from(text);
    if (!limit || characters.length <= limit) return text;
    return <span title={text}>{`${characters.slice(0, limit).join('').trimEnd()}…`}</span>;
}

/** Copies `text` to the clipboard, and says whether it did. */
export async function copyText(text: string, t: Translator) {
    try {
        await navigator.clipboard.writeText(text);
        void toast({ status: 'success', title: t('table.copied') });
    } catch {
        void toast({ status: 'danger', title: t('table.copy_failed') });
    }
}
