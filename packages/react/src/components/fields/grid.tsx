import { cn } from 'cn';
import type { ComponentProps, CSSProperties } from 'react';
import type { ColumnSpan } from '@/types';

/** A grid of `columns` columns from the `sm` breakpoint up, and of one column below it. */
export function GridLayout({ columns, className, style, ...props }: ComponentProps<'div'> & { columns: number }) {
    return (
        <div
            data-slot="grid"
            className={cn('grid gap-5 sm:grid-cols-[repeat(var(--grid-columns),minmax(0,1fr))]', className)}
            style={{ '--grid-columns': Math.max(1, columns), ...style } as CSSProperties}
            {...props}
        />
    );
}

/** The class and style that make an item of a grid of `columns` columns span `span` of them, at most all. */
export function columnSpan(span: ColumnSpan, columns: number): { className: string; style?: CSSProperties } {
    const spanned = span === 'full' ? columns : Math.max(1, span);
    if (spanned >= columns) return { className: 'sm:col-span-full' };
    return { className: 'sm:col-span-(--column-span)', style: { '--column-span': spanned } as CSSProperties };
}
