/** @module @internal */

import type {
    ColumnSpan,
    FusedGroup,
    GridDirection,
    ResponsiveColumnSpan,
    ResponsiveCount,
    ResponsiveOrder,
    Stat,
    ContainerSize,
} from './contract.gen';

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

// A column shrinks to nothing, so that a long value wraps rather than widens the grid, unless it `fits` its content, as
// a table's cell does: then its longest word holds it open, and the table's other columns give way to it.
export function tracks(columns: PerSize<number>, fits = false): { className: string; style: Record<string, string> } {
    const least = fits ? 'min-content' : '0';
    return responsiveStyle(
        mapValues(columns, (count) => `repeat(${count}, minmax(${least}, 1fr))`),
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

// How many columns of buttons that don't fit on one row take, so that every row but the last holds as many as the
// others and the last at most one fewer: the fewest rows whose columns, each as wide as its widest button, fit `room`.
// None when not even one button to a row fits.
export function balancedColumns(widths: readonly number[], gap: number, room: number): number | null {
    for (let rows = 2; rows <= widths.length; rows++) {
        const columns = Math.ceil(widths.length / rows);
        let width = gap * (columns - 1);
        for (let column = 0; column < columns; column++) {
            width += Math.max(...widths.filter((_, index) => index % columns === column));
        }
        if (width <= room) return columns;
    }
    return null;
}

// What one figure of an overview takes: a wide one has a range or a line beside it, and a long one is as wide as a phone.
type StatRoom = { isWide?: boolean; isLong?: boolean; hasLine?: boolean };

// One value draws no line.
export const hasLine = (stat: Pick<Stat, 'chart'>) => (stat.chart?.length ?? 0) > 1;

const greatestDivisor = (a: number, b: number): number => (b === 0 ? a : greatestDivisor(b, a % b));

// The fewest tracks that a row of each of these sizes parts evenly.
const sharedTracks = (rows: number[]) =>
    rows.reduce((tracks, size) => (tracks * size) / greatestDivisor(tracks, size), 1);

// How many of `count` each row holds, `most` at the most: as many as the other rows or one fewer, the fuller rows first.
// One row more where that makes them all alike, as nine of five at most stand three to a row.
function rowSizes(count: number, most: number): number[] {
    let rows = Math.ceil(count / most);
    if (count % rows !== 0 && count % (rows + 1) === 0 && count / (rows + 1) >= 3) rows++;
    const least = Math.floor(count / rows);
    return Array.from({ length: rows }, (_, row) => least + (row < count % rows ? 1 : 0));
}

// The places of an overview's figures on its card, whose rows they fill: two to a row at the most, where a wide one takes
// the row, three from 42rem, four from 56rem, and five from 80rem where none is wide. Of two or three from 42rem, a wide
// one is half as wide again as the others. The lines all stand beside their figures, or under them where a long one
// leaves its line no room, so that the figures of a row look alike.
export function statPlaces(stats: StatRoom[]): {
    columns: PerSize<number>;
    spans: ResponsiveColumnSpan[];
    isLineUnder: boolean;
} {
    const count = stats.length;
    const columns = gridColumns({ default: Math.min(2, count) });
    const spans = fillingSpans(
        columns,
        stats.map(({ isWide, isLong }) => ({
            columnSpan: { default: isWide || isLong ? ('full' as const) : 1, ...(!isWide && { md: 1 }) },
        })),
        1,
    );
    const weights = stats.map(({ isWide }) => (isWide ? 3 : 2));
    const weighs = count < 4 && new Set(weights).size > 1;
    for (const size of sizes.slice(sizes.indexOf('2xl'))) {
        const most = widths[size] < widths['4xl'] ? 3 : size === '7xl' && !stats.some(({ isWide }) => isWide) ? 5 : 4;
        if (weighs && most === 3) {
            columns[size] = weights.reduce((sum, weight) => sum + weight, 0);
            weights.forEach((weight, index) => (spans[index][size] = weight));
            continue;
        }
        const rows = count === 0 ? [] : rowSizes(count, most);
        columns[size] = sharedTracks(rows);
        rows.flatMap((held) => Array.from({ length: held }, () => columns[size] / held)).forEach(
            (span, index) => (spans[index][size] = span),
        );
    }
    return { columns, spans, isLineUnder: stats.some(({ hasLine, isLong }) => hasLine && isLong) };
}

type Placed = {
    columnSpan?: ResponsiveColumnSpan;
    columnStart?: ResponsiveCount;
    columnOrder?: ResponsiveOrder;
    visibleFrom?: Size;
};

// The most widgets on a row of a grid without columns of its own.
const WIDGET_COLUMNS: ResponsiveCount = { default: 1, '2xl': 2, '5xl': 3 };

const ownColumns = (columns: ResponsiveCount | undefined) =>
    columns && Object.keys(columns).length > 0 ? columns : undefined;

// The places of widgets in a grid, and a widget that a row would hold alone takes the row. Without `own` columns, the
// widgets of each row fill it, and where the rows can't all hold as many, those before the others are the wider.
export function widgetPlaces(
    own: ResponsiveCount | undefined,
    widgets: Placed[],
): { columns: PerSize<number>; spans: ResponsiveColumnSpan[] } {
    const columns = gridColumns(ownColumns(own) ?? WIDGET_COLUMNS);
    const spans = fillingSpans(columns, widgets, 1);
    if (ownColumns(own) || widgets.some(isPlaced)) return { columns, spans };
    const declared = widgets.map(({ columnSpan }) => cascade<ColumnSpan>(columnSpan, 1));
    for (const size of sizes) {
        const most = columns[size];
        const width = (index: number) => {
            const span = declared[index][size];
            return span === 'full' ? most : Math.min(Math.max(1, Math.floor(span)), most);
        };
        const rows = rowsOf(
            widgets.flatMap((widget, index) => (isShown(widget, size) ? [index] : [])),
            width,
            most,
        ).map((row) => ({ row, taken: row.reduce((sum, index) => sum + width(index), 0) }));
        columns[size] = sharedTracks(rows.map(({ taken }) => taken));
        for (const { row, taken } of rows) {
            for (const index of row) spans[index][size] = (columns[size] / taken) * width(index);
        }
    }
    return { columns, spans };
}

// In order, a run of widgets of one column each parts evenly, and wider ones take their row as it has room for them.
function rowsOf(order: number[], width: (index: number) => number, most: number): number[][] {
    const rows: number[][] = [];
    let run: number[] = [];
    const close = () => {
        if (run.length > 0 && run.every((index) => width(index) === 1)) {
            for (const held of rowSizes(run.length, most).reverse()) rows.push(run.splice(0, held));
        } else {
            let used = most;
            for (const index of run) {
                if (used + width(index) > most) {
                    rows.push([]);
                    used = 0;
                }
                rows.at(-1)!.push(index);
                used += width(index);
            }
        }
        run = [];
    };
    for (const index of order) {
        if (width(index) < most) {
            run.push(index);
            continue;
        }
        close();
        rows.push([index]);
    }
    close();
    return rows;
}

const isPlaced = (item: Placed) => item.columnStart !== undefined || item.columnOrder !== undefined;

const isShown = ({ visibleFrom }: Placed, size: Size) =>
    visibleFrom === undefined || sizes.indexOf(size) >= sizes.indexOf(visibleFrom);

// The span of each item at each size, where an item that its row would hold alone, with room left beside it, spans the
// row, as the grid places them in order. An item absent below a size leaves its place to the next there. Items placed
// by a start or an order keep their own spans, since the order of the rows is theirs.
export function fillingSpans(columns: PerSize<number>, items: Placed[], fallback: ColumnSpan): PerSize<ColumnSpan>[] {
    const spans = items.map((item) => cascade(item.columnSpan, fallback));
    if (items.some(isPlaced)) return spans;
    for (const size of sizes) {
        const count = columns[size];
        const width = (index: number) => {
            const span = spans[index][size];
            return span === 'full' ? count : Math.min(Math.max(1, Math.floor(span)), count);
        };
        const order = items.flatMap((item, index) => (isShown(item, size) ? [index] : []));
        let used = 0;
        order.forEach((index, at) => {
            if (used + width(index) > count) used = 0;
            const starts = used === 0;
            used += width(index);
            const next = order[at + 1];
            const alone = starts && used < count && (next === undefined || used + width(next) > count);
            if (alone) spans[index][size] = 'full';
            if (used >= count) used = 0;
        });
    }
    return spans;
}

// Tailwind's container sizes, in rem.
const widths: PerSize<number> = {
    default: 0,
    xs: 20,
    sm: 24,
    md: 28,
    lg: 32,
    xl: 36,
    '2xl': 42,
    '3xl': 48,
    '4xl': 56,
    '5xl': 64,
    '6xl': 72,
    '7xl': 80,
};

// How many columns a grid of widgets `width` rem wide has, and how many of them a widget spans.
export function spanAt(
    own: ResponsiveCount,
    columnSpan: ResponsiveColumnSpan | undefined,
    width: number,
): { count: number; span: ColumnSpan } {
    const size = sizes.filter((each) => width >= widths[each]).at(-1) ?? 'default';
    const count = gridColumns(ownColumns(own) ?? WIDGET_COLUMNS)[size];
    const span = cascade<ColumnSpan>(columnSpan, 1)[size];
    return { count, span: span === 'full' || span >= count ? 'full' : Math.max(1, Math.floor(span)) };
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

// Hides a widget in a grid narrower than the container size from which it shows.
export const HIDDEN_BELOW: Record<ContainerSize, string> = {
    xs: '@max-xs:hidden',
    sm: '@max-sm:hidden',
    md: '@max-md:hidden',
    lg: '@max-lg:hidden',
    xl: '@max-xl:hidden',
    '2xl': '@max-2xl:hidden',
    '3xl': '@max-3xl:hidden',
    '4xl': '@max-4xl:hidden',
    '5xl': '@max-5xl:hidden',
    '6xl': '@max-6xl:hidden',
    '7xl': '@max-7xl:hidden',
};

// The most columns that the group's `columns` names at any size, or one per field. A fused control never steps down
// with its container; it stacks instead where one row can't hold it.
export function rowColumns(group: FusedGroup): ResponsiveCount {
    const counts = Object.values(group.columns ?? {}).filter((count): count is number => typeof count === 'number');
    return { default: counts.length > 0 ? Math.max(...counts) : group.children.length };
}
