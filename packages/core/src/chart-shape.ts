/** @module @internal */

// `@halogenhq/core/chart-shape`: the rows and the series that a chart's drawing gives its library. Only the drawing
// imports it, which loads on its own, so it is an entry apart from the widget's (`@halogenhq/core/chart`).
import { router } from '@inertiajs/core';
import type { Chart } from './contract.gen';
import { isBrowserClick } from './url';

// `row` is the place of the row's label, or of its dataset among a scatter's points, and the figures are under
// `seriesKey` and its like.
export type ChartRow = { row: number; fill?: string } & Record<string, number | string | undefined>;

export const TOTAL = 'total';

export function seriesKey(index: number): string {
    return `series${index}`;
}

// The stretch of a line that leads to the bucket still in progress.
export function progressKey(index: number): string {
    return `progress${index}`;
}

export type CartesianShape = {
    rows: ChartRow[];
    horizontal: boolean;
    stacked: boolean;
    // Whether each line's last stretch is a series of its own, as a line changes its stroke only between series.
    splits: boolean;
    // How many lines the axis of values has. Three are enough to read a value from, and a highest value of one has two,
    // as a library would fill the third with a whole number above it.
    tickCount: number;
};

type CartesianOptions = {
    // One series over the groups of a column colours each group's bar.
    groups: boolean;
    marks: string[];
    partial: (row: number) => boolean;
    // Whether the bars say their totals above them (`saysTotals`).
    withTotals: boolean;
};

// Lines, areas and bars over the chart's labels. The bucket still in progress has a figure that isn't final, so its bar
// is paler and its line's last stretch apart.
export function cartesianShape(chart: Chart, options: CartesianOptions): CartesianShape {
    const { groups, marks, partial, withTotals } = options;
    const bars = chart.type === 'bar';
    const stacked = Boolean(chart.stacked) && chart.datasets.length > 1;
    const last = chart.labels.length - 1;
    const splits = !bars && partial(last);
    const figures = (row: number) => chart.datasets.map((dataset) => dataset.data?.[row] ?? 0);
    const sum = (values: number[]) => values.reduce((total, value) => total + value, 0);
    const rows = chart.labels.map((_, row) => {
        const values: ChartRow = { row };
        if (groups) values.fill = marks[row];
        if (bars && partial(row)) values.fillOpacity = 0.45;
        for (const [index, dataset] of chart.datasets.entries()) {
            if (!splits || row < last) values[seriesKey(index)] = dataset.data?.[row] ?? (withTotals ? 0 : undefined);
            if (splits && row >= last - 1) values[progressKey(index)] = dataset.data?.[row];
        }
        if (withTotals) values[TOTAL] = sum(figures(row));
        return values;
    });
    const highest = Math.max(...rows.map((_, row) => (stacked ? sum(figures(row)) : Math.max(...figures(row)))));
    return {
        rows,
        horizontal: bars && Boolean(chart.horizontal),
        stacked,
        splits,
        tickCount: Math.min(3, Math.max(2, Math.ceil(highest) + 1)),
    };
}

// How wide a category's label gets beside horizontal bars: half of the chart, and the tooltip and the table have it whole.
export function categoryRoom(chartWidth: number): number {
    return chartWidth / 2;
}

// Whether a tooltip lists the series `key` at `row`: not a total, and once where the two stretches of a line meet.
export function isListed(chart: Chart, key: string, row: number): boolean {
    return key !== TOTAL && (!key.startsWith('progress') || row === chart.labels.length - 1);
}

// A radar's spokes, each with the figure of every dataset.
export function radarRows(chart: Chart): ChartRow[] {
    return chart.labels.map((_, row) => ({
        row,
        ...Object.fromEntries(chart.datasets.map((dataset, index) => [seriesKey(index), dataset.data?.[row]])),
    }));
}

// `size` is the slice's share of the circle and `reach` its length, from 0 to 1, beside the `figure` that it stands for.
export type ChartSlice = { slice: string; row: number; figure: number; size: number; reach: number; fill: string };

// A pie's and a doughnut's slices are as wide as their figures. A polar area's are as wide as each other and as long as
// theirs.
export function chartSlices(chart: Chart, marks: string[]): ChartSlice[] {
    const figures = chart.labels.map((_, row) => chart.datasets[0]?.data?.[row] ?? 0);
    const largest = Math.max(...figures, 0) || 1;
    const polar = chart.type === 'polarArea';
    return figures.map((figure, row) => ({
        slice: `slice${row}`,
        row,
        figure,
        size: polar ? 1 : figure,
        reach: polar ? figure / largest : 1,
        fill: marks[row],
    }));
}

// The list of the records behind a bar or a slice: the dataset at `index` over the label at `row`.
export function markUrl(chart: Chart, index: number, row: number): string | undefined {
    return chart.datasets[index]?.urls?.[row] ?? undefined;
}

// A mouse reads a mark's value before it clicks. A finger hasn't, so its first tap on a row shows the value and its next
// one opens the records. `press` takes each press on the drawing, which comes before its click.
export function markClicks() {
    let isTouch = false;
    let shown: number | undefined;
    let tapped: number | undefined;
    return {
        press: (pointerType: string) => {
            isTouch = pointerType === 'touch';
            shown = tapped;
            tapped = undefined;
        },
        open: (url: string, row: number, event: MouseEvent) => {
            tapped = row;
            if (isTouch && shown !== row) return;
            if (isBrowserClick(event)) window.open(url, '_blank', 'noopener');
            else router.visit(url);
        },
    };
}

// The widest bar, in pixels, so that few of them across a wide card stay bars rather than blocks. One that says its
// total is narrower.
export const widestBar = (withTotals: boolean) => (withTotals ? 56 : 64);
