import type { Breakpoints, ColumnSpan, GridDirection } from '@halogenhq/core';
import { cn } from 'cn';
import type { ComponentProps, CSSProperties } from 'react';

const breakpoints = ['default', 'sm', 'md', 'lg', 'xl'] as const;

type Breakpoint = (typeof breakpoints)[number];

/** A value at every breakpoint. */
export type Responsive<T> = Record<Breakpoint, T>;

// Whole class names, so that Tailwind finds them. Each reads its breakpoint's custom property.
const gridClasses: Responsive<string> = {
    default: 'grid-cols-(--grid-columns)',
    sm: 'sm:grid-cols-(--grid-columns-sm)',
    md: 'md:grid-cols-(--grid-columns-md)',
    lg: 'lg:grid-cols-(--grid-columns-lg)',
    xl: 'xl:grid-cols-(--grid-columns-xl)',
};

const itemClasses: Responsive<string> = {
    default: 'col-(--grid-column)',
    sm: 'sm:col-(--grid-column-sm)',
    md: 'md:col-(--grid-column-md)',
    lg: 'lg:col-(--grid-column-lg)',
    xl: 'xl:col-(--grid-column-xl)',
};

/** Each breakpoint's value: its own, or else the one below it, or else `fallback`. */
function cascade<T>(values: Breakpoints<T> | undefined, fallback: T): Responsive<T> {
    let value = fallback;
    const all = {} as Responsive<T>;
    for (const breakpoint of breakpoints) {
        value = values?.[breakpoint] ?? value;
        all[breakpoint] = value;
    }
    return all;
}

/**
 * The class and style that give each breakpoint its value of the custom property `property`, read by `classes`. A
 * breakpoint whose value is the one below it inherits it.
 */
function responsiveStyle(values: Responsive<string>, property: string, classes: Responsive<string>) {
    const className: string[] = [];
    const style: Record<string, string> = {};
    breakpoints.forEach((breakpoint, index) => {
        if (index > 0 && values[breakpoint] === values[breakpoints[index - 1]]) return;
        className.push(classes[breakpoint]);
        style[breakpoint === 'default' ? property : `${property}-${breakpoint}`] = values[breakpoint];
    });
    return { className: className.join(' '), style: style as CSSProperties };
}

/** A grid's number of columns at each breakpoint: one below the first breakpoint that sets them, and at least one. */
export function gridColumns(columns: Breakpoints<number>): Responsive<number> {
    const all = cascade(columns, 1);
    for (const breakpoint of breakpoints) all[breakpoint] = Math.max(1, Math.floor(all[breakpoint]));
    return all;
}

/** A grid with `columns` columns at each breakpoint. */
export function GridLayout({
    columns,
    className,
    style,
    ...props
}: ComponentProps<'div'> & { columns: Responsive<number> }) {
    const tracks = responsiveStyle(
        mapValues(columns, (count) => `repeat(${count}, minmax(0, 1fr))`),
        '--grid-columns',
        gridClasses,
    );
    return (
        <div
            data-slot="grid"
            className={cn('grid gap-5', tracks.className, className)}
            style={{ ...tracks.style, ...style }}
            {...props}
        />
    );
}

// Whole class names, so that Tailwind finds them. Each reads its breakpoint's custom property.
const columnClasses: Responsive<string> = {
    default: 'columns-(--choice-columns)',
    sm: 'sm:columns-(--choice-columns-sm)',
    md: 'md:columns-(--choice-columns-md)',
    lg: 'lg:columns-(--choice-columns-lg)',
    xl: 'xl:columns-(--choice-columns-xl)',
};

/**
 * The options of a choice in `columns` columns at each breakpoint, which fill across, row by row, as a grid, or with
 * the `column` direction, down each column in turn, as CSS columns flow them.
 */
export function ChoiceGrid({
    columns,
    direction,
    className,
    style,
    ...props
}: ComponentProps<'div'> & { columns: Responsive<number>; direction?: GridDirection | null }) {
    const layout = choiceLayout(columns, direction);
    return (
        <div
            data-slot="grid"
            className={cn(layout.className, className)}
            style={{ ...layout.style, ...style }}
            {...props}
        />
    );
}

/** The class and style that lay a choice's options out as [`ChoiceGrid`] does, for a control that renders its own box. */
export function choiceLayout(columns: Responsive<number>, direction?: GridDirection | null) {
    if (direction === 'column') {
        const counts = responsiveStyle(mapValues(columns, String), '--choice-columns', columnClasses);
        return { className: cn('block gap-5 *:mb-3 *:break-inside-avoid', counts.className), style: counts.style };
    }
    const tracks = responsiveStyle(
        mapValues(columns, (count) => `repeat(${count}, minmax(0, 1fr))`),
        '--grid-columns',
        gridClasses,
    );
    return { className: cn('grid gap-5', tracks.className), style: tracks.style };
}

/**
 * The class and style that place an item in a grid of `columns` columns at each breakpoint: it spans its `columnSpan`,
 * or else `fallback`, from its `columnStart`, or else from where the grid flows it. A span or start past the grid's
 * last column stops at it, so that the grid never grows columns of its own.
 */
export function gridItem(
    columns: Responsive<number>,
    item: { columnSpan?: Breakpoints<ColumnSpan>; columnStart?: Breakpoints<number> },
    fallback: ColumnSpan,
): { className: string; style: CSSProperties } {
    const spans = cascade(item.columnSpan, fallback);
    const starts = cascade<number | undefined>(item.columnStart, undefined);
    const placements = mapValues(columns, (count, breakpoint) => {
        const start = starts[breakpoint];
        const first = start === undefined ? undefined : Math.min(Math.max(1, Math.floor(start)), count);
        const span = spans[breakpoint];
        const spanned = Math.min(span === 'full' ? count : Math.max(1, Math.floor(span)), count - (first ?? 1) + 1);
        if (first !== undefined) return `${first} / span ${spanned}`;
        // Spanning every column reads the same at every breakpoint, which then share one class.
        return spanned === count ? '1 / -1' : `span ${spanned} / span ${spanned}`;
    });
    return responsiveStyle(placements, '--grid-column', itemClasses);
}

function mapValues<T, U>(values: Responsive<T>, f: (value: T, breakpoint: Breakpoint) => U): Responsive<U> {
    const all = {} as Responsive<U>;
    for (const breakpoint of breakpoints) all[breakpoint] = f(values[breakpoint], breakpoint);
    return all;
}
