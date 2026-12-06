import type { ColorColumn } from '@halogenhq/core';
import { cn } from 'cn';
import { CopyIcon } from 'lucide-react';
import type { ColumnCellProps } from '@/components/columns/column-cell';
import { Placeholder } from '@/components/columns/placeholder';
import { copyText } from '@/components/columns/text-column';
import { Button } from '@/components/ui/button';
import { useTranslator } from '@/lib/i18n';

/**
 * The value, a CSS color, as a swatch beside its text, which names it to everyone who can't tell the swatch apart, or
 * a swatch for each color of a list, on one line or, with `wrap`, on as many as they take. `copyable` adds a button
 * that copies the colors.
 */
export function ColorColumnCell({ column, value }: ColumnCellProps<ColorColumn>) {
    const t = useTranslator();
    const colors = (Array.isArray(value) ? value : [value]).filter(
        (color): color is string => typeof color === 'string' && color !== '',
    );
    if (!colors.length) return <Placeholder />;
    return (
        <span className="inline-flex items-center gap-1.5">
            <span className={cn('inline-flex items-center gap-x-2 gap-y-1', column.wrap && 'flex-wrap')}>
                {colors.map((color, index) => (
                    <span key={index} className="inline-flex items-center gap-1.5">
                        {/* Set through the element's style, which a strict CSP allows, and ignored when not a color. */}
                        <span
                            aria-hidden
                            className="size-4 shrink-0 rounded-sm border"
                            style={{ backgroundColor: color }}
                        />
                        <span className="font-mono text-xs">{color}</span>
                    </span>
                ))}
            </span>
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
