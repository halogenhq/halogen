import type { ColorColumn } from '@halogenhq/core';
import { CopyIcon } from 'lucide-react';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { Placeholder } from '@/components/columns/placeholder';
import { Button } from '@/components/patterns/button';
import { copyText } from '@/lib/clipboard';
import { cn } from '@/lib/cn';
import { useTranslator } from '@/lib/i18n';

export function colorsOf(value: unknown): string[] {
    return (Array.isArray(value) ? value : [value]).filter(
        (color): color is string => typeof color === 'string' && color !== '',
    );
}

// The text names the color to everyone who can't tell the swatch apart.
export function ColorSwatches({ colors, wrap }: { colors: string[]; wrap?: boolean }) {
    return (
        <span data-cell-values="" className={cn('inline-flex items-center gap-x-2 gap-y-1', wrap && 'flex-wrap')}>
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
                    iconOnly
                    size="xs"
                    aria-label={t('table.copy', { label: column.label })}
                    onClick={() => copyText(colors.join(', '), t)}
                >
                    <CopyIcon />
                </Button>
            )}
        </span>
    );
}
