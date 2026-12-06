import type { TextEntry } from '@halogenhq/core';
import { cn } from 'cn';
import { CopyIcon } from 'lucide-react';
import type { CSSProperties } from 'react';
import { isBlank } from '@/components/columns/placeholder';
import { copyText, TextItem, valueText, type TextFormat } from '@/components/columns/text-column';
import { Icon } from '@/components/icon';
import { Button } from '@/components/ui/button';
import { useTranslator } from '@/lib/i18n';

const instant = /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}/;

/**
 * The value as text, formatted as a text column formats it (see `TextColumnCell`): its `labels[value]`, a number or
 * an amount of money with `numeric`, or a date with `format`, between `prefix` and `suffix`, colored or in a `badge`.
 * A timestamp without a `format` shows in the viewer's locale and time zone, and a boolean as yes or no. A list shows
 * its items separated by commas, one per line with `list`, or as bullet points with `bulleted`, the first
 * `limitList` of them. `limit` cuts each item and `lineClamp` the text's lines, and `icon` leads the value. Without a
 * value it shows its `placeholder`, as on the create page.
 */
export function TextEntryContent({ component, value }: { component: TextEntry; value: unknown }) {
    const t = useTranslator();
    const items = (Array.isArray(value) ? value : [value]).filter((item) => !isBlank(item));
    if (!items.length) return <p className="text-sm text-muted-foreground">{component.placeholder ?? '—'}</p>;
    const shown = component.limitList ? items.slice(0, component.limitList) : items;
    const more = items.length - shown.length;
    const labels = [
        ...(component.labels ?? []),
        { value: true, label: t('values.true') },
        { value: false, label: t('values.false') },
    ];
    const format = (item: unknown): TextFormat => ({
        ...component,
        labels,
        format: component.format ?? (typeof item === 'string' && instant.test(item) ? 'dateTime' : null),
    });
    const moreText = more > 0 && <span>{t('table.list.more', { count: more })}</span>;
    const clamp: CSSProperties | undefined = component.lineClamp
        ? {
              display: '-webkit-box',
              WebkitBoxOrient: 'vertical',
              WebkitLineClamp: component.lineClamp,
              overflow: 'hidden',
          }
        : undefined;

    const values = component.bulleted ? (
        <ul className="flex list-disc flex-col gap-1 ps-5">
            {shown.map((item, index) => (
                <li key={index}>
                    <TextItem format={format(item)} item={item} last />
                </li>
            ))}
            {moreText && <li className="list-none">{moreText}</li>}
        </ul>
    ) : (
        <p
            className={cn(
                'min-w-0 break-words whitespace-pre-line',
                component.list ? 'flex flex-col items-start gap-1' : component.badge && 'flex flex-wrap gap-1',
            )}
            style={component.list || component.badge ? undefined : clamp}
        >
            {shown.map((item, index) => (
                <TextItem
                    key={index}
                    format={format(item)}
                    item={item}
                    last={!!component.list || index === shown.length - 1}
                />
            ))}
            {moreText && <> {moreText}</>}
        </p>
    );

    return (
        <div className="flex min-w-0 items-start gap-1.5 text-sm text-muted-foreground">
            {component.icon && <Icon name={component.icon} className="mt-0.5 size-4 shrink-0" aria-hidden />}
            {values}
        </div>
    );
}

/** A button that copies the entry's value, the items of a list separated by commas, to the clipboard. */
export function CopyButton({ label, value }: { label: string; value: unknown }) {
    const t = useTranslator();
    const items = (Array.isArray(value) ? value : [value]).filter((item) => !isBlank(item));
    if (!items.length) return null;
    return (
        <Button
            variant="ghost"
            size="icon-xs"
            aria-label={t('table.copy', { label })}
            onClick={() => copyText(items.map(valueText).join(', '), t)}
        >
            <CopyIcon />
        </Button>
    );
}
