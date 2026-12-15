import type { GridDirection } from '@halogenhq/core';
import { choiceLayout, tracks, type PerSize } from '@halogenhq/core/grid';
import type { ComponentProps, CSSProperties } from 'react';
import { cn } from '@/lib/cn';

// The grid is its own container, so that the same grid in a modal and on a page each lay out by the width they have.
export function GridLayout({
    columns,
    className,
    style,
    ...props
}: ComponentProps<'div'> & { columns: PerSize<number> }) {
    const layout = tracks(columns);
    return (
        <div data-slot="grid-container" className="@container">
            <div
                data-slot="grid"
                className={cn('grid gap-x-field-x gap-y-field', layout.className, className)}
                style={{ ...(layout.style as CSSProperties), ...style }}
                {...props}
            />
        </div>
    );
}

export function ChoiceGrid({
    columns,
    direction,
    className,
    style,
    ...props
}: ComponentProps<'div'> & { columns: PerSize<number>; direction?: GridDirection | null }) {
    const layout = choiceLayout(columns, direction);
    return (
        <div data-slot="grid-container" className="@container">
            <div
                data-slot="grid"
                className={cn(layout.className, className)}
                style={{ ...(layout.style as CSSProperties), ...style }}
                {...props}
            />
        </div>
    );
}
