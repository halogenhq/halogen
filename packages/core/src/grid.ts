import type { ColumnSpan, GridDirection, ResponsiveColumnSpan, ResponsiveCount, ResponsiveOrder } from './contract.gen';

const sizes = ['default', 'xs', 'sm', 'md', 'lg', 'xl', '2xl', '3xl', '4xl', '5xl', '6xl', '7xl'] as const;

type Size = (typeof sizes)[number];

export type PerSize<T> = Record<Size, T>;

// Whole class names, so that Tailwind finds them through the preset's `@source`. Each reads its container size's
// custom property.
const gridClasses: PerSize<string> = {
    default: 'grid-cols-(--grid-columns)',
    xs: '@xs:grid-cols-(--grid-columns-xs)',
    sm: '@sm:grid-cols-(--grid-columns-sm)',
    md: '@md:grid-cols-(--grid-columns-md)',
    lg: '@lg:grid-cols-(--grid-columns-lg)',
    xl: '@xl:grid-cols-(--grid-columns-xl)',
    '2xl': '@2xl:grid-cols-(--grid-columns-2xl)',
    '3xl': '@3xl:grid-cols-(--grid-columns-3xl)',
    '4xl': '@4xl:grid-cols-(--grid-columns-4xl)',
    '5xl': '@5xl:grid-cols-(--grid-columns-5xl)',
    '6xl': '@6xl:grid-cols-(--grid-columns-6xl)',
    '7xl': '@7xl:grid-cols-(--grid-columns-7xl)',
};

const itemClasses: PerSize<string> = {
    default: 'col-(--grid-column)',
    xs: '@xs:col-(--grid-column-xs)',
    sm: '@sm:col-(--grid-column-sm)',
    md: '@md:col-(--grid-column-md)',
    lg: '@lg:col-(--grid-column-lg)',
    xl: '@xl:col-(--grid-column-xl)',
    '2xl': '@2xl:col-(--grid-column-2xl)',
    '3xl': '@3xl:col-(--grid-column-3xl)',
    '4xl': '@4xl:col-(--grid-column-4xl)',
    '5xl': '@5xl:col-(--grid-column-5xl)',
    '6xl': '@6xl:col-(--grid-column-6xl)',
    '7xl': '@7xl:col-(--grid-column-7xl)',
};

const orderClasses: PerSize<string> = {
    default: 'order-(--grid-order)',
    xs: '@xs:order-(--grid-order-xs)',
    sm: '@sm:order-(--grid-order-sm)',
    md: '@md:order-(--grid-order-md)',
    lg: '@lg:order-(--grid-order-lg)',
    xl: '@xl:order-(--grid-order-xl)',
    '2xl': '@2xl:order-(--grid-order-2xl)',
    '3xl': '@3xl:order-(--grid-order-3xl)',
    '4xl': '@4xl:order-(--grid-order-4xl)',
    '5xl': '@5xl:order-(--grid-order-5xl)',
    '6xl': '@6xl:order-(--grid-order-6xl)',
    '7xl': '@7xl:order-(--grid-order-7xl)',
};

const columnClasses: PerSize<string> = {
    default: 'columns-(--choice-columns)',
    xs: '@xs:columns-(--choice-columns-xs)',
    sm: '@sm:columns-(--choice-columns-sm)',
    md: '@md:columns-(--choice-columns-md)',
    lg: '@lg:columns-(--choice-columns-lg)',
    xl: '@xl:columns-(--choice-columns-xl)',
    '2xl': '@2xl:columns-(--choice-columns-2xl)',
    '3xl': '@3xl:columns-(--choice-columns-3xl)',
    '4xl': '@4xl:columns-(--choice-columns-4xl)',
    '5xl': '@5xl:columns-(--choice-columns-5xl)',
    '6xl': '@6xl:columns-(--choice-columns-6xl)',
    '7xl': '@7xl:columns-(--choice-columns-7xl)',
};

// Each size's value: its own, or else the one below it, or else `fallback`.
function cascade<T>(values: Partial<PerSize<T>> | undefined, fallback: T): PerSize<T> {
    let value = fallback;
    const all = {} as PerSize<T>;
    for (const size of sizes) {
        value = values?.[size] ?? value;
        all[size] = value;
    }
    return all;
}

// A size whose value is the size below it's inherits its custom property, so it takes no class of its own.
function responsiveStyle(
    values: PerSize<string>,
    property: string,
    classes: PerSize<string>,
): { className: string; style: Record<string, string> } {
    const className: string[] = [];
    const style: Record<string, string> = {};
    sizes.forEach((size, index) => {
        if (index > 0 && values[size] === values[sizes[index - 1]]) return;
        className.push(classes[size]);
        style[size === 'default' ? property : `${property}-${size}`] = values[size];
    });
    return { className: className.join(' '), style };
}

function mapValues<T, U>(values: PerSize<T>, f: (value: T, size: Size) => U): PerSize<U> {
    const all = {} as PerSize<U>;
    for (const size of sizes) all[size] = f(values[size], size);
    return all;
}

// One column below the schema's first step, and never fewer than one.
export function gridColumns(columns: ResponsiveCount): PerSize<number> {
    const all = cascade(columns, 1);
    for (const size of sizes) all[size] = Math.max(1, Math.floor(all[size]));
    return all;
}

export function tracks(columns: PerSize<number>): { className: string; style: Record<string, string> } {
    return responsiveStyle(
        mapValues(columns, (count) => `repeat(${count}, minmax(0, 1fr))`),
        '--grid-columns',
        gridClasses,
    );
}

// The `column` direction flows the options down each column in turn, as CSS columns do.
export function choiceLayout(
    columns: PerSize<number>,
    direction?: GridDirection | null,
): { className: string; style: Record<string, string> } {
    if (direction === 'column') {
        const counts = responsiveStyle(mapValues(columns, String), '--choice-columns', columnClasses);
        return { className: `block gap-5 *:mb-3 *:break-inside-avoid ${counts.className}`, style: counts.style };
    }
    const layout = tracks(columns);
    return { className: `grid gap-5 ${layout.className}`, style: layout.style };
}

// A span or a start past the grid's last column stops at it, so that the grid never grows columns of its own.
export function gridItem(
    columns: PerSize<number>,
    item: { columnSpan?: ResponsiveColumnSpan; columnStart?: ResponsiveCount; columnOrder?: ResponsiveOrder },
    fallback: ColumnSpan,
): { className: string; style: Record<string, string> } {
    const spans = cascade(item.columnSpan, fallback);
    const starts = cascade<number | undefined>(item.columnStart, undefined);
    const placements = mapValues(columns, (count, size) => {
        const start = starts[size];
        const first = start === undefined ? undefined : Math.min(Math.max(1, Math.floor(start)), count);
        const span = spans[size];
        const spanned = Math.min(span === 'full' ? count : Math.max(1, Math.floor(span)), count - (first ?? 1) + 1);
        if (first !== undefined) return `${first} / span ${spanned}`;
        // Spanning every column reads the same at every size, which then share one class.
        return spanned === count ? '1 / -1' : `span ${spanned} / span ${spanned}`;
    });
    const placed = responsiveStyle(placements, '--grid-column', itemClasses);
    if (!item.columnOrder || Object.keys(item.columnOrder).length === 0) return placed;
    const orders = responsiveStyle(
        mapValues(cascade(item.columnOrder, 0), (order) => String(Math.trunc(order))),
        '--grid-order',
        orderClasses,
    );
    return { className: `${placed.className} ${orders.className}`, style: { ...placed.style, ...orders.style } };
}
