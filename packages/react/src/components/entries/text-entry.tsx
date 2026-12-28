import { colorClass, splitList, type TextEntry } from '@halogenhq/core';
import { formatDate } from '@halogenhq/core/formatted-date';
import { forValue, isBlank, valueText } from '@halogenhq/core/table';
import { type TextFormat, FONT_WEIGHTS } from '@halogenhq/core/value-look';
import { CopyIcon } from 'lucide-react';
import { useState, type ReactNode } from 'react';
import { FONT_FAMILIES, LINE_CLAMP, lines, TEXT_SIZES, TextItem } from '@/components/columns/text-column';
import { Icon } from '@/components/icon';
import { Button } from '@/components/patterns/button';
import { SharedTips } from '@/components/patterns/tip';
import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { copyText } from '@/lib/clipboard';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';

const instant = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}/;

// Formats a value as a text column does (`TextColumnCell`), in the page's foreground. A timestamp without a `format`
// shows as a date and a time.
export function TextEntryContent({
    component,
    value,
    linked = false,
}: {
    component: TextEntry;
    value: unknown;
    linked?: boolean;
}) {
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
    const iconOf = (item: unknown) => forValue(component.icons, item)?.icon;
    const format = (item: unknown): TextFormat => ({
        ...component,
        linked,
        badgeIcon: iconOf(item),
        format: component.format ?? (typeof item === 'string' && instant.test(item) ? 'dateTime' : undefined),
    });
    const type = cn(
        TEXT_SIZES[component.size ?? 'sm'],
        // On the baseline of the values beside it.
        component.size === 'xs' && 'leading-5',
        component.weight && FONT_WEIGHTS[component.weight],
        component.fontFamily && FONT_FAMILIES[component.fontFamily],
    );
    const unwrapped = component.wrap === false;
    const clamp = component.lineClamp ? lines(component.lineClamp) : undefined;
    const more = hidden > 0 && !component.expandableLimitedList && (
        <span className="text-muted-foreground">{t('table.list.more', { count: hidden })}</span>
    );

    let values: ReactNode;
    if (component.html) {
        // The server rendered the Markdown, or took the HTML, and sanitized it with the rich editor's allow-list.
        values = (
            <div
                className={cn('rich-content min-w-0', type, clamp && LINE_CLAMP)}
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
        const clamped = !component.list && !component.badge && !unwrapped ? clamp : undefined;
        values = (
            <p
                className={cn(
                    'min-w-0',
                    unwrapped ? 'truncate' : 'break-words whitespace-pre-line',
                    component.list ? 'flex flex-col items-start gap-1' : component.badge && 'flex flex-wrap gap-1',
                    type,
                    clamped && LINE_CLAMP,
                )}
                style={clamped}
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
    // The tooltip of a text that the entry cuts stands outside the paragraph, which can't hold it.
    if (component.words || component.limit) values = <SharedTips>{values}</SharedTips>;
    const moment = component.dateTooltip && typeof items[0] === 'string' ? items[0] : undefined;
    const dateTooltip = moment
        ? formatDate(moment, {
              format: component.dateTooltip!,
              locale,
              timeZone: component.timezone ?? timeZone,
              dateStyle: component.dateStyle ?? undefined,
              timeStyle: component.timeStyle ?? undefined,
          })?.text
        : undefined;
    if (dateTooltip && !component.tooltip) {
        values = (
            <Tooltip>
                <TooltipTrigger className="relative min-w-0 hit-area cursor-default text-start">
                    {values}
                </TooltipTrigger>
                <TooltipContent>{dateTooltip}</TooltipContent>
            </Tooltip>
        );
    }
    const ownIcon = items.length === 1 ? iconOf(items[0]) : undefined;
    const shownIcon = ownIcon ? !component.badge && ownIcon : component.icon;
    const icon = shownIcon && (
        <Icon
            name={shownIcon}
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
                    className="-mx-px px-0"
                    aria-expanded={expanded}
                    onClick={() => setExpanded(!expanded)}
                >
                    {expanded ? t('table.list.show_less') : t('table.list.show_more', { count: hidden })}
                </Button>
            )}
        </div>
    );
}

// A button that copies the entry's value, the items of a list separated by commas, to the clipboard.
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
            className="-my-0.5"
            aria-label={t('table.copy', { label })}
            onClick={() => copyText(text, t)}
        >
            <CopyIcon />
        </Button>
    );
}
