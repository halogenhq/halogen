import {
    cellState,
    colorClass,
    type FontFamily,
    type FontWeight,
    formatDate,
    formatNumber,
    limitWords,
    proseClass,
    splitList,
    type TextColumn,
    type TextSize,
    type Translator,
} from '@halogenhq/core';
import { awaitsLazyState } from '@halogenhq/core/table';
import { CopyIcon } from 'lucide-react';
import { useLayoutEffect, useRef, useState, type CSSProperties, type ReactNode } from 'react';
import type { ColumnCellProps, RowLinkWrapper } from '@/components/columns/column-cell';
import { forValue } from '@/components/columns/color';
import { isBlank, Placeholder } from '@/components/columns/placeholder';
import { Icon } from '@/components/icon';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Skeleton } from '@/components/ui/skeleton';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { copyText } from '@/lib/clipboard';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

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
 * description of its own. `link` wraps the value, or the placeholder, in the row's link, which the value names. A
 * `truncate` cell, such as a table's title, keeps its value and description to one line each, cut with an ellipsis,
 * and shows the whole value in a tooltip while it is cut.
 */
export function TextColumnCell({
    column,
    value,
    record,
    link,
    truncate = false,
}: ColumnCellProps<TextColumn> & { link?: RowLinkWrapper; truncate?: boolean }) {
    const t = useTranslator();
    const timeZone = useTimeZone();
    const locale = useFormattingLocale();
    const [expanded, setExpanded] = useState(false);
    const wrap = link ?? ((content: ReactNode) => content);
    // A lazy column's value arrives after the row, once the table shows.
    if (awaitsLazyState(column, record)) {
        return (
            <span className="inline-flex">
                <Skeleton aria-hidden className="h-4 w-16" />
                <span className="sr-only">{t('table.lazy_value', { label: column.label })}</span>
            </span>
        );
    }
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
                  locale,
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
        // Wrapped text flows as lines, which `lineClamp` counts, rather than as a row of boxes, and so does cut text,
        // whose last line the ellipsis ends.
        const layout = column.list
            ? 'flex flex-col items-start gap-1'
            : column.wrap
              ? 'block whitespace-normal break-words'
              : truncate
                ? 'block truncate'
                : 'inline-flex flex-wrap items-center gap-1';
        const shown = (
            <>
                {limited.map((item, index) => (
                    <TextItem
                        key={index}
                        format={format}
                        item={item}
                        last={column.list || index === limited.length - 1}
                    />
                ))}
                {more}
            </>
        );
        content =
            truncate && !tooltip && layout === 'block truncate' ? (
                <CutText className={type}>{shown}</CutText>
            ) : (
                <span className={cn(layout, type)} style={column.wrap ? clamp : undefined}>
                    {shown}
                </span>
            );
    }
    if (tooltip) {
        // Inside the row's link, the value itself shows the tooltip, since a link holds no button. Its line is shorter
        // than a target, which core's hit area makes up: 24 px with a mouse, 44 px on a coarse pointer.
        content = (
            <Tooltip>
                <TooltipTrigger
                    className={cn('relative hit-area cursor-default text-start', truncate && 'block max-w-full')}
                    render={link ? <span /> : undefined}
                >
                    {content}
                </TooltipTrigger>
                <TooltipContent>{tooltip}</TooltipContent>
            </Tooltip>
        );
    }

    return (
        <span className={cn('inline-flex items-center gap-1.5', truncate && 'max-w-full')}>
            {icon && <Icon name={icon} className="size-4 shrink-0 text-muted-foreground" aria-hidden />}
            <span className={cn('inline-flex flex-col items-start', truncate && 'min-w-0 *:max-w-full')}>
                {wrap(content)}
                {!isBlank(descriptionValue) && (
                    <span
                        data-cell-description=""
                        className={cn('text-xs text-muted-foreground', truncate ? 'truncate' : 'whitespace-normal')}
                    >
                        {valueText(descriptionValue)}
                    </span>
                )}
                {hidden > 0 && column.expandableLimitedList && (
                    <Button
                        variant="link"
                        size="xs"
                        className="h-auto px-0 text-primary-text"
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

/**
 * Text cut to its line, with an ellipsis, which shows whole in a tooltip while it is cut. Its line is measured as it
 * draws and as it resizes, and only cut text holds a tooltip, whose hidden copy of the text the page would otherwise
 * hold for every row.
 */
function CutText({ className, children }: { className?: string; children: ReactNode }) {
    const line = useRef<HTMLSpanElement>(null);
    const [cut, setCut] = useState(false);
    useLayoutEffect(() => {
        const element = line.current!;
        setCut(element.scrollWidth > element.clientWidth);
    });
    useLayoutEffect(() => {
        const element = line.current!;
        const observer = new ResizeObserver(() => setCut(element.scrollWidth > element.clientWidth));
        observer.observe(element);
        return () => observer.disconnect();
    }, []);
    return (
        <span ref={line} className={cn('block truncate', className)}>
            {cut ? (
                <Tooltip type="label">
                    <TooltipTrigger className="cursor-default" render={<span />}>
                        {children}
                    </TooltipTrigger>
                    <TooltipContent>{children}</TooltipContent>
                </Tooltip>
            ) : (
                children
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
    const locale = useFormattingLocale();
    const tone = forValue(format.colors, item)?.color ?? format.color ?? undefined;
    const content = (
        <>
            {format.prefix}
            {formatted(format, item, format.timezone ?? timeZone, locale, t)}
            {format.suffix}
        </>
    );
    if (format.badge)
        return (
            <Badge
                data-halogen-badge=""
                data-halogen-color={tone ?? 'gray'}
                className={colorClass(tone ?? 'gray', 'subtle')}
            >
                {content}
            </Badge>
        );
    return (
        <span className={tone && colorClass(tone, 'text')}>
            {content}
            {!last && ', '}
        </span>
    );
}

/**
 * The value as its label, yes or no, number or date in `locale`, date in `timeZone` or text, which `words` and `limit`
 * cut.
 */
function formatted(options: TextFormat, item: unknown, timeZone: string, locale: string, t: Translator): ReactNode {
    const label = forValue(options.labels, item)?.label;
    if (label !== undefined) return <Cut text={label} options={options} />;
    if (typeof item === 'boolean') return t(item ? 'values.true' : 'values.false');
    const number = options.numeric && formatNumber(item, options.numeric, locale);
    if (number) return number;
    const date =
        options.format && typeof item === 'string'
            ? formatDate(options.format, item, {
                  locale,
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
