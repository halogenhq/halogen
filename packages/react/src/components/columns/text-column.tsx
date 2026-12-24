import {
    avatarClass,
    initials,
    trimEnd,
    cellState,
    colorClass,
    type Column,
    type FontFamily,
    type FontWeight,
    formatNumber,
    limitWords,
    type Records,
    type ResourceRecord,
    splitList,
    type TextColumn,
    type TextSize,
    type Translator,
} from '@halogenhq/core';
import { codeName } from '@halogenhq/core/codes';
import { formatDate } from '@halogenhq/core/formatted-date';
import { fallbackLocale } from '@halogenhq/core/content-locales';
import { awaitsLazyState } from '@halogenhq/core/table';
import { CopyIcon } from 'lucide-react';
import { createContext, use, useLayoutEffect, useRef, useState, type CSSProperties, type ReactNode } from 'react';
import type { ColumnCellProps, RowLinkWrapper } from '@/components/columns/column-cell';
import { forValue } from '@/components/columns/color';
import { isBlank, LazyPlaceholder, Placeholder } from '@/components/columns/placeholder';
import { Icon } from '@/components/icon';
import { Peek } from '@/components/peek';
import { FallbackLocale } from '@/components/patterns/fallback-locale';
import { StatusBadge } from '@/components/patterns/status-badge';
import { Suspense } from '@/components/suspense';
import { Avatar, AvatarFallback } from '@/components/ui/avatar';
import { Tip } from '@/components/patterns/tip';
import { Button } from '@/components/patterns/button';
import { copyText } from '@/lib/clipboard';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useLanguage, useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

const PhoneNumber = lazyExport(chunks.phoneNumber, 'PhoneNumber');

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

// The records of the list around a cell. How long ago a moment was counts again as a response brings them, even in a row
// that doesn't render since its record is the same.
export const RecordsContext = createContext<Records | null>(null);

// Cuts a text after the lines that the style of `lines` sets.
export const LINE_CLAMP = 'line-clamp-(--lines)';

export const lines = (count: number) => ({ '--lines': count }) as CSSProperties;

// A cell's `text-align` doesn't reach the items of a flex box, so each box follows the alignment that its cell states.
export const CELL_ITEMS =
    'items-start group-data-[align=center]/cell:items-center group-data-[align=end]/cell:items-end';

// A crowded table would squeeze a description to its longest word, so it keeps to the title's measure.
export const CELL_DESCRIPTION =
    'whitespace-normal group-data-fluid/cell:w-max group-data-fluid/cell:max-w-48 @3xl:group-data-fluid/cell:max-w-80';

// A table narrows a text that wraps to its longest word before it scrolls, so the text keeps a readable measure.
const WRAPPED = 'whitespace-normal group-data-fluid/cell:min-w-64';

// The muted line under a cell's value: the server's own for the record, or another of its fields.
export function cellDescription(column: Column, record: ResourceRecord) {
    const field = 'description' in column && typeof column.description === 'string' ? column.description : undefined;
    const description = cellState(record, column.name)?.description ?? (field && record[field]);
    return isBlank(description) ? undefined : valueText(description);
}

// A `truncate` cell, such as a table's title, keeps its value and description to one line each.
export function TextColumnCell({
    column,
    value,
    record,
    link,
    truncate = false,
    description,
}: ColumnCellProps<TextColumn> & { link?: RowLinkWrapper; truncate?: boolean; description?: string }) {
    const t = useTranslator();
    const timeZone = useTimeZone();
    const locale = useFormattingLocale();
    const [expanded, setExpanded] = useState(false);
    const wrap = link ?? ((content: ReactNode) => content);
    if (column.dateTooltip === 'since') use(RecordsContext);
    if (awaitsLazyState(column, record)) return <LazyPlaceholder label={column.label} />;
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
    const icon = own?.icon ?? column.icon;
    // A badge holds the icon of its one value.
    const badgeIcon = column.badge && items.length === 1 ? icon : undefined;
    const dateTooltip =
        column.dateTooltip && typeof state === 'string'
            ? formatDate(state, {
                  format: column.dateTooltip,
                  locale,
                  timeZone: column.timezone ?? timeZone,
                  dateStyle: column.dateStyle ?? undefined,
                  timeStyle: column.timeStyle ?? undefined,
              })?.text
            : undefined;
    const tooltip = own?.tooltip ?? column.tooltip ?? dateTooltip;
    const format: TextFormat = {
        ...column,
        ...(own?.color && { colors: [], color: own.color }),
        linked: !!link || !!tooltip,
        badgeIcon,
    };
    const clamp = column.lineClamp ? lines(column.lineClamp) : undefined;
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
                className={cn('rich-content', WRAPPED, type, clamp && LINE_CLAMP)}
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
            ? cn('flex flex-col gap-1', CELL_ITEMS)
            : column.wrap
              ? cn('block break-words', WRAPPED)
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
                {/* The space stands where the boxes flow as text, as in a card's title. */}
                {more && <> {more}</>}
            </>
        );
        content =
            truncate && !tooltip && layout === 'block truncate' ? (
                <CutText className={type}>{shown}</CutText>
            ) : (
                <span
                    data-cell-list={column.list ? '' : undefined}
                    className={cn(layout, type, column.wrap && clamp && LINE_CLAMP)}
                    style={column.wrap ? clamp : undefined}
                >
                    {shown}
                </span>
            );
    }
    const fallback = fallbackLocale(record, column.name);
    if (fallback) {
        content = (
            <span className="inline-flex max-w-full items-center gap-1.5">
                {content}
                <FallbackLocale locale={fallback} />
            </span>
        );
    }
    if (tooltip) {
        // Inside the row's link, the value itself shows the tooltip, since a link holds no button. Its line is shorter
        // than a target, which core's hit area makes up: 24 px with a mouse, 44 px on a coarse pointer.
        content = (
            <Tip
                text={tooltip}
                className={cn('relative hit-area cursor-default text-start', truncate && 'block max-w-full')}
                render={link ? <span /> : undefined}
            >
                {content}
            </Tip>
        );
    }

    const block = (
        <span className={cn('inline-flex flex-col', CELL_ITEMS, truncate && 'min-w-0 *:max-w-full')}>
            <Peek
                url={own?.peek}
                label={column.label}
                beside={!!link || !!tooltip || !!column.html || !!column.phone}
                className={cn(truncate && 'block max-w-full')}
            >
                {wrap(content)}
            </Peek>
            {description && (
                <span
                    data-cell-description=""
                    className={cn(
                        'text-[0.8125rem]/4.5 font-normal text-muted-foreground',
                        truncate ? 'truncate' : CELL_DESCRIPTION,
                    )}
                >
                    {description}
                </span>
            )}
            {hidden > 0 && column.expandableLimitedList && (
                <Button
                    variant="link"
                    size="xs"
                    // Without the button's own padding and border, its words start where the list's do.
                    className="-mx-px px-0"
                    aria-expanded={expanded}
                    onClick={() => setExpanded(!expanded)}
                >
                    {expanded ? t('table.list.show_less') : t('table.list.show_more', { count: hidden })}
                </Button>
            )}
        </span>
    );

    return (
        <span className={cn('inline-flex items-center gap-1.5', truncate && 'max-w-full')}>
            {icon && !badgeIcon ? (
                // The text sets the value's baseline, which the icon before it would set at its bottom edge.
                <span className={cn('inline-flex items-baseline gap-1.5', truncate && 'min-w-0')}>
                    <Icon name={icon} className="size-4 shrink-0 self-center text-muted-foreground" aria-hidden />
                    {block}
                </span>
            ) : (
                block
            )}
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

// Only cut text has a tooltip, since the rest shows whole.
function CutText({ className, children }: { className?: string; children: ReactNode }) {
    const line = useRef<HTMLSpanElement>(null);
    const [cut, setCut] = useState(false);
    useLayoutEffect(() => {
        const element = line.current!;
        setCut(element.scrollWidth > element.clientWidth);
    }, [children, className]);
    useLayoutEffect(() => {
        const element = line.current!;
        const observer = new ResizeObserver(() => setCut(element.scrollWidth > element.clientWidth));
        observer.observe(element);
        return () => observer.disconnect();
    }, []);
    return (
        <span ref={line} className={cn('block truncate', className)}>
            {cut ? (
                <Tip type="label" text={children} className="cursor-default" render={<span />}>
                    {children}
                </Tip>
            ) : (
                children
            )}
        </span>
    );
}

// How a text column or a text entry shows each of its values.
export type TextFormat = Pick<
    TextColumn,
    | 'avatar'
    | 'badge'
    | 'color'
    | 'colors'
    | 'labels'
    | 'nameOf'
    | 'format'
    | 'numeric'
    | 'phone'
    | 'prefix'
    | 'suffix'
    | 'limit'
    | 'words'
    | 'timezone'
    | 'dateStyle'
    | 'timeStyle'
> & {
    // The codes that `nameOf` names beside the value's, whose name one of them may share.
    codes?: string[];
    // Whether a link or a button holds the value, where a phone number can't be a link of its own.
    linked?: boolean;
    // The icon of the badge's value, which the badge holds.
    badgeIcon?: TextColumn['icon'];
};

type ItemProps = { format: TextFormat; item: unknown; last: boolean };

export function TextItem(props: ItemProps) {
    const { format, item } = props;
    if (!format.avatar) return <TextValue {...props} />;
    const name = forValue(format.labels, item)?.label ?? valueText(item);
    return (
        <span className="inline-flex max-w-full items-center gap-2 align-middle">
            {/* Decorative: the name follows it. */}
            <Avatar size="sm" aria-hidden="true">
                <AvatarFallback
                    className={cn('font-semibold group-data-[size=sm]/avatar:text-[0.625rem]', avatarClass(name))}
                >
                    {initials(name)}
                </AvatarFallback>
            </Avatar>
            <span className="min-w-0 truncate">
                <TextValue {...props} />
            </span>
        </span>
    );
}

function TextValue({ format, item, last }: ItemProps) {
    const t = useTranslator();
    const timeZone = useTimeZone();
    const locale = useFormattingLocale();
    const language = useLanguage();
    if (format.format === 'since') use(RecordsContext);
    const tone = forValue(format.colors, item)?.color ?? format.color ?? undefined;
    const content = (
        <>
            {format.prefix}
            {formatted(format, item, format.timezone ?? timeZone, locale, language, t)}
            {format.suffix}
        </>
    );
    if (format.badge)
        return (
            <StatusBadge
                color={tone ?? 'gray'}
                icon={format.badgeIcon && <Icon name={format.badgeIcon} aria-hidden data-icon="inline-start" />}
            >
                {content}
            </StatusBadge>
        );
    const isZero = !!format.numeric && Number(item) === 0;
    return (
        <span className={tone ? colorClass(tone, 'text') : isZero ? 'text-muted-foreground' : undefined}>
            {content}
            {!last && ', '}
        </span>
    );
}

function formatted(
    options: TextFormat,
    item: unknown,
    timeZone: string,
    locale: string,
    language: string,
    t: Translator,
): ReactNode {
    const label = forValue(options.labels, item)?.label;
    if (label !== undefined) return <Cut text={label} options={options} />;
    if (options.nameOf && typeof item === 'string') {
        // The server that renders the page may name the code otherwise than the browser.
        return (
            <span suppressHydrationWarning>
                <Cut text={codeName(options.nameOf, item, language, options.codes)} options={options} />
            </span>
        );
    }
    if (options.phone && typeof item === 'string') {
        return (
            <Suspense fallback={item}>
                <PhoneNumber value={item} format={options.phone} linked={!!options.linked} />
            </Suspense>
        );
    }
    if (typeof item === 'boolean') return t(item ? 'values.true' : 'values.false');
    const number = options.numeric && formatNumber(item, { locale, ...options.numeric });
    if (number) return number;
    const date =
        options.format && typeof item === 'string'
            ? formatDate(item, {
                  format: options.format,
                  locale,
                  timeZone,
                  dateStyle: options.dateStyle ?? undefined,
                  timeStyle: options.timeStyle ?? undefined,
              })
            : null;
    if (date) {
        return (
            <time
                suppressHydrationWarning
                dateTime={date.machine}
                title={options.format === 'dateTime' ? undefined : date.full}
            >
                {date.text}
            </time>
        );
    }
    return <Cut text={valueText(item)} options={options} />;
}

export function valueText(value: unknown) {
    return typeof value === 'object' ? JSON.stringify(value) : String(value);
}

function Cut({ text, options: { words, limit } }: { text: string; options: TextFormat }) {
    const kept = words ? limitWords(text, words).text : text;
    const characters = Array.from(kept);
    const cut = limit && characters.length > limit ? `${trimEnd(characters.slice(0, limit).join(''))}…` : kept;
    if (cut === text) return text;
    return (
        <Tip type="label" text={text} render={<span />}>
            {cut}
        </Tip>
    );
}
