import type { GridDirection } from '@halogenhq/core';
import { choiceLayout, tracks, type PerSize } from '@halogenhq/core/grid';
import type { ComponentProps, CSSProperties } from 'react';
import { cn } from '@/lib/cn';

// The grid is its own container, so that the same grid in a modal and on a page each lay out by the width they have. A
// grid that `fits` its content, as a table's cell holds, is none: a container's width ignores its content, and the
// table would squeeze the cell to nothing.
export function GridLayout({
    columns,
    fits = false,
    className,
    style,
    ...props
}: ComponentProps<'div'> & { columns: PerSize<number>; fits?: boolean }) {
    const layout = tracks(columns, fits);
    return (
        <div data-slot="grid-container" className={cn(!fits && '@container')}>
            <div
                data-slot="grid"
                // The cards of a page's sections stand as far apart as its other cards.
                className={cn(
                    'grid gap-x-4 gap-y-5 has-[>*>[data-halogen-section]]:gap-y-4',
                    layout.className,
                    className,
                )}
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
