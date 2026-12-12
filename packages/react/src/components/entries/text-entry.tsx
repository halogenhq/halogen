import { colorClass, formatDate, proseClass, splitList, type TextEntry } from '@halogenhq/core';
import { CopyIcon } from 'lucide-react';
import { useState, type CSSProperties, type ReactNode } from 'react';
import { isBlank } from '@/components/columns/placeholder';
import {
    FONT_FAMILIES,
    FONT_WEIGHTS,
    TEXT_SIZES,
    TextItem,
    valueText,
    type TextFormat,
} from '@/components/columns/text-column';
import { Icon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { copyText } from '@/lib/clipboard';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

const instant = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}/;

/**
 * The value as text, in the page's foreground, formatted as a text column formats it (see `TextColumnCell`): its
 * `labels[value]`, a number or an amount of money with `numeric`, or a date with `format` at the lengths of
 * `dateStyle` and `timeStyle`, in the entry's `timezone` or else the panel's, between `prefix` and `suffix`, colored or
 * in a `badge`; or, with `html`, the HTML that the server rendered from Markdown or sanitized, as rich text. A
 * timestamp without a `format` shows as a date and a time, and a boolean as yes or no. Text with a `separator` splits
 * into a list's items. A list shows its items separated by commas, one per line with `list`, or as bullet points with
 * `bulleted`, the first `limitList` of them, which `expandableLimitedList` offers to show all of. `words` and `limit`
 * cut each item, and `lineClamp` the text's lines; the text wraps unless `wrap` is `false`. `size`, `weight` and
 * `fontFamily` set its type, `icon` sits before the value or, with `iconPosition`, after it, in `iconColor`, and
 * `dateTooltip` shows the moment on hover or focus. Without a value it shows its `placeholder`, or a dash.
 */
export function TextEntryContent({ component, value }: { component: TextEntry; value: unknown }) {
    const t = useTranslator();
    const timeZone = useTimeZone();
    const locale = useFormattingLocale();
    const [expanded, setExpanded] = useState(false);
    const items = (
        typeof value === 'string' && component.separator
            ? splitList(value, component.separator)
            : Array.isArray(value)
              ? value
              : [value]
    ).filter((item) => !isBlank(item));
    if (!items.length) return <p className="text-sm text-muted-foreground">{component.placeholder ?? '—'}</p>;
    const limited = component.limitList && !expanded ? items.slice(0, component.limitList) : items;
    const hidden = component.limitList ? items.length - component.limitList : 0;
    const format = (item: unknown): TextFormat => ({
        ...component,
        format: component.format ?? (typeof item === 'string' && instant.test(item) ? 'dateTime' : undefined),
    });
    const type = cn(
        TEXT_SIZES[component.size ?? 'sm'],
        component.weight && FONT_WEIGHTS[component.weight],
        component.fontFamily && FONT_FAMILIES[component.fontFamily],
    );
    const unwrapped = component.wrap === false;
    const clamp: CSSProperties | undefined = component.lineClamp
        ? {
              display: '-webkit-box',
              WebkitBoxOrient: 'vertical',
              WebkitLineClamp: component.lineClamp,
              overflow: 'hidden',
          }
        : undefined;
    const more = hidden > 0 && !component.expandableLimitedList && (
        <span className="text-muted-foreground">{t('table.list.more', { count: hidden })}</span>
    );

    let values: ReactNode;
    if (component.html) {
        // The server rendered the Markdown, or took the HTML, and sanitized it with the rich editor's allow-list.
        values = (
            <div
                className={cn(proseClass, 'min-w-0', type)}
                style={clamp}
                dangerouslySetInnerHTML={{ __html: String(items[0]) }}
            />
        );
    } else if (component.bulleted) {
        values = (
            <ul className={cn('flex list-disc flex-col gap-1 ps-5 marker:text-muted-foreground', type)}>
                {limited.map((item, index) => (
                    <li key={index}>
                        <TextItem format={format(item)} item={item} last />
                    </li>
                ))}
                {more && <li className="list-none">{more}</li>}
            </ul>
        );
    } else {
        values = (
            <p
                className={cn(
                    'min-w-0',
                    unwrapped ? 'truncate' : 'break-words whitespace-pre-line',
                    component.list ? 'flex flex-col items-start gap-1' : component.badge && 'flex flex-wrap gap-1',
                    type,
                )}
                style={component.list || component.badge || unwrapped ? undefined : clamp}
            >
                {limited.map((item, index) => (
                    <TextItem
                        key={index}
                        format={format(item)}
                        item={item}
                        last={!!component.list || index === limited.length - 1}
                    />
                ))}
                {more && <> {more}</>}
            </p>
        );
    }
    const moment = component.dateTooltip && typeof items[0] === 'string' ? items[0] : undefined;
    const dateTooltip = moment
        ? formatDate(component.dateTooltip!, moment, {
              locale,
              timeZone: component.timezone ?? timeZone,
              dateStyle: component.dateStyle ?? undefined,
              timeStyle: component.timeStyle ?? undefined,
          })?.text
        : undefined;
    if (dateTooltip && !component.tooltip) {
        values = (
            <Tooltip>
                <TooltipTrigger className="min-w-0 cursor-default text-start">{values}</TooltipTrigger>
                <TooltipContent>{dateTooltip}</TooltipContent>
            </Tooltip>
        );
    }
    const icon = component.icon && (
        <Icon
            name={component.icon}
            className={cn(
                'mt-0.5 size-4 shrink-0',
                component.iconColor ? colorClass(component.iconColor, 'text') : 'text-muted-foreground',
            )}
            aria-hidden
        />
    );
    const after = component.iconPosition === 'after';

    return (
        <div className="flex min-w-0 flex-col items-start gap-1">
            <div className="flex max-w-full min-w-0 items-start gap-1.5 text-foreground">
                {!after && icon}
                {values}
                {after && icon}
            </div>
            {hidden > 0 && component.expandableLimitedList && (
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
        </div>
    );
}

/** A button that copies the entry's value, the items of a list separated by commas, to the clipboard. */
export function CopyButton({ label, value }: { label: string; value: unknown }) {
    const t = useTranslator();
    const items = (Array.isArray(value) ? value : [value]).filter((item) => !isBlank(item));
    if (!items.length) return null;
    const text = items
        .map((item) => (typeof item === 'object' ? JSON.stringify(item, null, 2) : valueText(item)))
        .join(', ');
    return (
        <Button
            variant="ghost"
            size="icon-xs"
            aria-label={t('table.copy', { label })}
            onClick={() => copyText(text, t)}
        >
            <CopyIcon />
        </Button>
    );
}
