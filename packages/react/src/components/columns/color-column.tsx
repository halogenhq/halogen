import type { ColorColumn } from '@halogenhq/core';
import { CopyIcon } from 'lucide-react';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { Placeholder } from '@/components/columns/placeholder';
import { Button } from '@/components/ui/button';
import { copyText } from '@/lib/clipboard';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

/** The CSS colors of a value: the value itself, or each item of a list, leaving out what isn't text. */
export function colorsOf(value: unknown): string[] {
    return (Array.isArray(value) ? value : [value]).filter(
        (color): color is string => typeof color === 'string' && color !== '',
    );
}

/**
 * A swatch beside the text of each of `colors`, which names it to everyone who can't tell the swatch apart, on one
 * line or, with `wrap`, on as many as they take.
 */
export function ColorSwatches({ colors, wrap }: { colors: string[]; wrap?: boolean }) {
    return (
        <span className={cn('inline-flex items-center gap-x-2 gap-y-1', wrap && 'flex-wrap')}>
            {colors.map((color, index) => (
                // The text sets the baseline, which an empty swatch would set at its bottom edge.
                <span key={index} className="inline-flex items-baseline gap-1.5">
                    {/* Set through the element's style, which a strict CSP allows, and ignored when not a color. */}
                    <span
                        aria-hidden
                        className="size-4 shrink-0 self-center rounded-sm border"
                        style={{ backgroundColor: color }}
                    />
                    <span className="font-mono text-xs">{color}</span>
                </span>
            ))}
        </span>
    );
}

/**
 * The value, a CSS color, as a swatch beside its text, which names it to everyone who can't tell the swatch apart, or
 * a swatch for each color of a list, on one line or, with `wrap`, on as many as they take. `copyable` adds a button
 * that copies the colors.
 */
export function ColorColumnCell({ column, value }: ColumnCellProps<ColorColumn>) {
    const t = useTranslator();
    const colors = colorsOf(value);
    if (!colors.length) return <Placeholder />;
    return (
        <span className="inline-flex items-center gap-1.5">
            <ColorSwatches colors={colors} wrap={column.wrap} />
            {column.copyable && (
                <Button
                    variant="ghost"
                    size="icon-xs"
                    aria-label={t('table.copy', { label: column.label })}
                    onClick={() => copyText(colors.join(', '), t)}
                >
                    <CopyIcon />
                </Button>
            )}
        </span>
    );
}
