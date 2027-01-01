/** @module @internal */

// `@halogenhq/core/chart-layout`: where the marks, the ticks and the labels of a drawing go. Only a drawing whose library
// doesn't place them imports it.
import type { ChartFormats } from './chart';
import { categoryRoom, progressKey, seriesKey, TOTAL, type CartesianShape, type ChartRow } from './chart-shape';
import {
    AXIS,
    extentOf,
    fitted,
    isWithin,
    LINE,
    niceTicks,
    scaleOf,
    shownTicks,
    TICK_GAP,
    type Measure,
    type Plot,
    type Point,
    type Size,
    type Tick,
} from './chart-scale';
import type { Chart } from './contract.gen';

export {
    anchorBeside,
    AXIS,
    extentOf,
    LINE,
    niceTicks,
    onCircle,
    scaleOf,
    shownTicks,
    TICK_GAP,
    type Measure,
    type Plot,
    type Point,
    type Size,
} from './chart-scale';

// Where a series starts and ends over a row, which is the ends of its part of a stack. None where it has no figure.
type Span = { from: number; to: number };
type Series = {
    key: string;
    index: number;
    isProgress: boolean;
    spans: (Span | undefined)[];
};

type Options = {
    chart: Chart;
    shape: CartesianShape;
    size: Size;
    rtl: boolean;
    measure: Measure;
    format: ChartFormats;
    withTotals: boolean;
};

export type CartesianLayout = {
    plot: Plot;
    series: Series[];
    // Lowest to highest.
    domain: [number, number];
    // Every tick of the values, whose grid lines stay where a label has no room.
    lines: number[];
    values: Tick[];
    categories: Tick[];
    // The room of a category along its axis.
    band: number;
    categoryAt: (row: number) => number;
    valueAt: (value: number) => number;
    rowAt: (point: Point) => number | undefined;
};

const figure = (row: ChartRow, key: string) => row[key] as number | undefined;

// Bars stack the negative figures under the axis, away from the positive ones.
function stack(rows: ChartRow[], keys: string[], isSigned: boolean): (Span | undefined)[][] {
    const ends = rows.map(() => ({ up: 0, down: 0 }));
    return keys.map((key) =>
        rows.map((row, index) => {
            const value = figure(row, key);
            const side = isSigned && (value ?? 0) < 0 ? 'down' : 'up';
            const from = ends[index][side];
            const to = from + (value ?? 0);
            ends[index][side] = to;
            return value === undefined ? undefined : { from, to };
        }),
    );
}

function seriesOf(chart: Chart, { rows, stacked, splits }: CartesianShape, isBars: boolean): Series[] {
    const drawn = (keyOf: (index: number) => string, isProgress: boolean) => {
        const keys = chart.datasets.map((_, index) => keyOf(index));
        const spans = stacked ? stack(rows, keys, isBars) : keys.map((key) => stack(rows, [key], isBars)[0]);
        return keys.map((key, index) => ({ key, index, isProgress, spans: spans[index] }));
    };
    return [...drawn(seriesKey, false), ...(splits ? drawn(progressKey, true) : [])];
}

export function cartesianLayout({ chart, shape, size, rtl, measure, format, withTotals }: Options): CartesianLayout {
    const { rows, horizontal, tickCount } = shape;
    const isBars = chart.type === 'bar';
    const count = rows.length;
    const series = seriesOf(chart, { ...shape, stacked: shape.stacked || withTotals }, isBars);
    const ends = series.flatMap(({ spans }) => spans.flatMap((span) => (span ? [span.from, span.to] : [])));
    const ticks = niceTicks(extentOf(ends), tickCount, true);
    const domain: [number, number] = [ticks[0], ticks[ticks.length - 1]];

    const written = ticks.map((value) => ({ value, text: format.value(value) }));
    const named = chart.labels.map((label, value) => {
        const text = format.label(label);
        return { value, text: horizontal ? fitted(text, categoryRoom(size.width), measure) : text };
    });

    // Room for the half of the last label, and of the highest value's, past the plot.
    const end = withTotals ? 0 : 12;
    const top = withTotals ? 20 : 12;
    const widest = Math.max(0, ...(horizontal ? named : written).map(({ text }) => measure(text)));
    const side = withTotals ? 0 : Math.round(widest) + TICK_GAP;
    const plot = {
        left: rtl ? end : side,
        top,
        width: Math.max(0, size.width - side - end),
        height: Math.max(0, size.height - top - AXIS),
    };

    const [across, down]: [number, number][] = [
        rtl ? [plot.left + plot.width, plot.left] : [plot.left, plot.left + plot.width],
        [plot.top + plot.height, plot.top],
    ];
    const valueAt = scaleOf(domain, horizontal ? across : down);
    const first = isBars || count === 1 ? -0.5 : 0;
    const along = horizontal ? ([plot.top, plot.top + plot.height] as [number, number]) : across;
    const categoryAt = scaleOf([first, count - 1 - first], along);
    const length = horizontal ? plot.height : plot.width;

    const wide = { length: size.width, sizeOf: (tick: Tick) => measure(tick.text) };
    const high = { length: size.height, sizeOf: () => LINE };
    return {
        plot,
        series,
        domain,
        lines: ticks.map(valueAt),
        values: shownTicks(
            written.map((tick) => ({ ...tick, at: valueAt(tick.value) })),
            { ...(horizontal ? wide : high), gap: 5 },
        ),
        categories: shownTicks(
            named.map((tick) => ({ ...tick, at: categoryAt(tick.value) })),
            { ...(horizontal ? high : wide), gap: horizontal ? 0 : withTotals ? 8 : 24 },
        ),
        band: length / count,
        categoryAt,
        valueAt,
        rowAt: (point) => {
            if (!isWithin(point, plot)) return undefined;
            const row = scaleOf([along[0], along[1]], [first, count - 1 - first])(horizontal ? point.y : point.x);
            return Math.min(Math.max(Math.round(row), 0), count - 1);
        },
    };
}

type BarPlaces = { width: number; step: number };

// A tenth of the band stays free on each side of its bars, which are 4 px apart. A bar no wider than `widest` stays in
// the middle of its share, so that few of them across a wide card stay bars rather than blocks.
export function barPlaces(band: number, count: number, widest: number): BarPlaces {
    const room = band * 0.8;
    const gap = room > (count - 1) * 4 ? 4 : 0;
    const share = (room - (count - 1) * gap) / count;
    const slot = share > 1 ? Math.floor(share) : share;
    return { width: Math.min(slot, widest), step: slot + gap };
}

// The widest bar, in pixels. One that says its total is narrower.
export const widestBar = (withTotals: boolean) => (withTotals ? 56 : 64);

// The bar under `point`, where a library's own bars don't say it: the dataset at `index` over the label at `row`.
export function barAt(
    layout: CartesianLayout,
    { horizontal, stacked }: CartesianShape,
    withTotals: boolean,
    point: Point,
): { index: number; row: number } | undefined {
    const row = layout.rowAt(point);
    if (row === undefined) return undefined;
    const isStacked = stacked || withTotals;
    const count = isStacked ? 1 : layout.series.length;
    const { width, step } = barPlaces(layout.band, count, widestBar(withTotals));
    const [across, along] = horizontal ? [point.y, point.x] : [point.x, point.y];
    const bar = layout.series.find(({ index, spans }) => {
        const span = spans[row];
        if (!span) return false;
        const middle = layout.categoryAt(row) + (isStacked ? 0 : (index - (count - 1) / 2) * step);
        const [from, to] = [layout.valueAt(span.from), layout.valueAt(span.to)];
        return Math.abs(across - middle) <= width / 2 && along >= Math.min(from, to) && along <= Math.max(from, to);
    });
    return bar && { index: bar.index, row };
}

export const totalOf = (row: ChartRow) => figure(row, TOTAL) ?? 0;
