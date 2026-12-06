import {
    cellState,
    formatDate,
    formatNumber,
    limitWords,
    proseClass,
    splitList,
    type FontFamily,
    type FontWeight,
    type TextColumn,
    type TextSize,
    type Translator,
} from '@halogenhq/core';
import { cn } from 'cn';
import { CopyIcon } from 'lucide-react';
import { useState, type CSSProperties, type ReactNode } from 'react';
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

export const TEXT_SIZES: Record<TextSize, string> = { xs: 'text-xs', sm: 'text-sm', md: 'text-base', lg: 'text-lg' };

export const FONT_WEIGHTS: Record<FontWeight, string> = {
    thin: 'font-thin',
    extralight: 'font-extralight',
    light: 'font-light',
    normal: 'font-normal',
    medium: 'font-medium',
    semibold: 'font-semibold',
    bold: 'font-bold',
    extrabold: 'font-extrabold',
    black: 'font-black',
};

export const FONT_FAMILIES: Record<FontFamily, string> = { sans: 'font-sans', serif: 'font-serif', mono: 'font-mono' };

/**
 * The value as text: its `labels[value]`, a boolean as yes or no in the viewer's language, a number or an amount of
 * money with `numeric`, or a timestamp with `format` in the viewer's locale and at the lengths of `dateStyle` and
 * `timeStyle`, in the column's `timezone` or else the panel's, between `prefix` and `suffix`; or, with `html`, the
 * sanitized HTML that the server rendered. Text with a `separator` splits into a list's items. A list shows its items
 * separated by commas, one per line with `list`, or as bullet points with `bulleted`, the first `limitList` of them,
 * which `expandableLimitedList` offers to show all of. A `badge` shows each in a badge, and `colors[value]` or `color`
 * (gray by default) colors it. `words` and `limit` cut the text with the whole text on hover, and `wrap` and
 * `lineClamp` let it run onto more lines. `size`, `weight` and `fontFamily` set its type. A missing value shows
 * `default` as any other, or else the `placeholder`. `icon` leads the value, the record's `description` attribute
 * follows it, `tooltip`, or the date of `dateTooltip`, shows on hover or focus of the value, and `copyable` adds a copy
 * button. What the record's row carries for the cell (`cellState`) gives it a tooltip, a color, an icon or a
 * description of its own. `link` wraps the value, or the placeholder, in the row's link, which the value names.
 */
export function TextColumnCell({
    column,
    value,
    record,
    link,
}: ColumnCellProps<TextColumn> & { link?: RowLinkWrapper }) {
    const t = useTranslator();
    const timeZone = useTimeZone();
    const [expanded, setExpanded] = useState(false);
    const wrap = link ?? ((content: ReactNode) => content);
    const state = isBlank(value) ? column.default : value;
    if (isBlank(state)) return wrap(<Placeholder text={column.placeholder} />);
    const own = cellState(record, column.name);
    const items =
        typeof state === 'string' && column.separator
            ? splitList(state, column.separator)
            : Array.isArray(state)
              ? state
              : [state];
    const limited = column.limitList && !expanded ? items.slice(0, column.limitList) : items;
    const hidden = column.limitList ? items.length - column.limitList : 0;
    const descriptionValue = own?.description ?? (column.description ? record[column.description] : undefined);
    const icon = own?.icon ?? column.icon;
    const format: TextFormat = own?.color ? { ...column, colors: [], color: own.color } : column;
    const dateTooltip =
        column.dateTooltip && typeof state === 'string'
            ? formatDate(column.dateTooltip, state, {
                  timeZone: column.timezone ?? timeZone,
                  dateStyle: column.dateStyle ?? undefined,
                  timeStyle: column.timeStyle ?? undefined,
              })?.text
            : undefined;
    const tooltip = own?.tooltip ?? column.tooltip ?? dateTooltip;
    const clamp: CSSProperties | undefined = column.lineClamp
        ? { display: '-webkit-box', WebkitBoxOrient: 'vertical', WebkitLineClamp: column.lineClamp, overflow: 'hidden' }
        : undefined;
    const type = cn(
        column.size && TEXT_SIZES[column.size],
        column.weight && FONT_WEIGHTS[column.weight],
        column.fontFamily && FONT_FAMILIES[column.fontFamily],
    );
    const more = hidden > 0 && !column.expandableLimitedList && (
        <span className="text-muted-foreground">{t('table.list.more', { count: hidden })}</span>
    );

    let content: ReactNode;
    if (column.html) {
        // The server rendered the Markdown, or took the HTML, and sanitized it with the rich editor's allow-list.
        content = (
            <div
                className={cn(proseClass, 'whitespace-normal', type)}
                style={clamp}
                dangerouslySetInnerHTML={{ __html: String(state) }}
            />
        );
    } else if (column.bulleted) {
        content = (
            <ul className={cn('flex list-disc flex-col gap-1 ps-5 marker:text-muted-foreground', type)}>
                {limited.map((item, index) => (
                    <li key={index}>
                        <TextItem format={format} item={item} last />
                    </li>
                ))}
                {more && <li className="list-none">{more}</li>}
            </ul>
        );
    } else {
        // Wrapped text flows as lines, which `lineClamp` counts, rather than as a row of boxes.
        const layout = column.list
            ? 'flex flex-col items-start gap-1'
            : column.wrap
              ? 'block whitespace-normal break-words'
              : 'inline-flex flex-wrap items-center gap-1';
        content = (
            <span className={cn(layout, type)} style={column.wrap ? clamp : undefined}>
                {limited.map((item, index) => (
                    <TextItem
                        key={index}
                        format={format}
                        item={item}
                        last={column.list || index === limited.length - 1}
                    />
                ))}
                {more}
            </span>
        );
    }
    if (tooltip) {
        // Inside the row's link, the value itself shows the tooltip, since a link holds no button. Its line is shorter
        // than a target, which the button's hit area makes up.
        content = (
            <Tooltip>
                <TooltipTrigger
                    className="relative cursor-default text-start after:absolute after:inset-x-0 after:-inset-y-0.5 pointer-coarse:after:-inset-y-3"
                    render={link ? <span /> : undefined}
                >
                    {content}
                </TooltipTrigger>
                <TooltipContent>{tooltip}</TooltipContent>
            </Tooltip>
        );
    }

    return (
        <span className="inline-flex items-center gap-1.5">
            {icon && <Icon name={icon} className="size-4 shrink-0 text-muted-foreground" aria-hidden />}
            <span className="inline-flex flex-col items-start">
                {wrap(content)}
                {!isBlank(descriptionValue) && (
                    <span className="text-xs whitespace-normal text-muted-foreground">
                        {valueText(descriptionValue)}
                    </span>
                )}
                {hidden > 0 && column.expandableLimitedList && (
                    <Button
                        variant="link"
                        size="xs"
                        className="h-auto px-0"
                        aria-expanded={expanded}
                        onClick={() => setExpanded(!expanded)}
                    >
                        {expanded ? t('table.list.show_less') : t('table.list.show_more', { count: hidden })}
                    </Button>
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
    | 'badge'
    | 'color'
    | 'colors'
    | 'labels'
    | 'format'
    | 'numeric'
    | 'prefix'
    | 'suffix'
    | 'limit'
    | 'words'
    | 'timezone'
    | 'dateStyle'
    | 'timeStyle'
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
            {formatted(format, item, format.timezone ?? timeZone, t)}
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

/** The value as its label, yes or no, number, date in `timeZone` or text, which `words` and `limit` cut. */
function formatted(options: TextFormat, item: unknown, timeZone: string, t: Translator): ReactNode {
    const label = forValue(options.labels, item)?.label;
    if (label !== undefined) return <Cut text={label} options={options} />;
    if (typeof item === 'boolean') return t(item ? 'values.true' : 'values.false');
    const number = options.numeric && formatNumber(item, options.numeric);
    if (number) return number;
    const date =
        options.format && typeof item === 'string'
            ? formatDate(options.format, item, {
                  timeZone,
                  dateStyle: options.dateStyle ?? undefined,
                  timeStyle: options.timeStyle ?? undefined,
              })
            : null;
    if (date) {
        return (
            <time dateTime={date.machine} title={options.format === 'dateTime' ? undefined : date.full}>
                {date.text}
            </time>
        );
    }
    return <Cut text={valueText(item)} options={options} />;
}

/** A value as text, or as JSON when it is an object. */
export function valueText(value: unknown) {
    return typeof value === 'object' ? JSON.stringify(value) : String(value);
}

/** The text cut after `words` words and then `limit` characters, with the whole text on hover. */
function Cut({ text, options: { words, limit } }: { text: string; options: TextFormat }) {
    const kept = words ? limitWords(text, words).text : text;
    const characters = Array.from(kept);
    const cut = limit && characters.length > limit ? `${characters.slice(0, limit).join('').trimEnd()}…` : kept;
    if (cut === text) return text;
    return <span title={text}>{cut}</span>;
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
