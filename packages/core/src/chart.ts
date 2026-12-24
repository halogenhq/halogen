// `@halogenhq/core/chart`: how a chart widget reads its buckets and comparisons. Only a renderer's widgets import it, so
// it is an entry of its own, which the panel's shell leaves out.
import { chartColor } from './color-map';
import type { Chart, Interval, StatComparison, StatRange } from './contract.gen';
import { formatNumber } from './format';
import type { MessageKey, Replacements } from './i18n';

export function isChartEmpty(chart: Chart): boolean {
    const points = chart.type === 'scatter' || chart.type === 'bubble';
    return points
        ? chart.datasets.every((dataset) => (dataset.points ?? []).length === 0)
        : chart.labels.length === 0 || chart.datasets.every((dataset) => (dataset.data ?? []).length === 0);
}

// A pie, a doughnut and a polar area draw their first dataset, a slice for each label.
export function isSliced(chart: Chart): boolean {
    return chart.type === 'pie' || chart.type === 'doughnut' || chart.type === 'polarArea';
}

// Upright bars that stand on one base line say their totals, so they need no axis of values.
export function saysTotals(chart: Chart): boolean {
    return chart.type === 'bar' && !chart.horizontal && (chart.datasets.length === 1 || Boolean(chart.stacked));
}

// Each dataset's colour, its own or the palette's next, or a colour for each label: a pie's slices, and the groups of a
// column that one series counts, rather than buckets of time.
export function chartMarks(chart: Chart, colorsGroups: boolean): { groups: boolean; marks: string[] } {
    const groups =
        colorsGroups &&
        chart.type === 'bar' &&
        !chart.interval &&
        chart.datasets.length === 1 &&
        !chart.datasets[0].color;
    return {
        groups,
        marks:
            isSliced(chart) || groups
                ? chart.labels.map((_, index) => chartColor(null, index))
                : chart.datasets.map((dataset, index) => chartColor(dataset.color, index)),
    };
}

// What a chart without a height of its own holds, so that the charts of a row and their placeholders agree. Those above
// a list are lower, as the list is what the user came for, and lower still beside its counts.
export const CHART_HEIGHT = { regular: 220, compact: 160, band: 148 } as const;

export type ChartSize = keyof typeof CHART_HEIGHT;

// The height that a horizontal bar's label needs, and the value axis under the bars.
const ROW = 20;
const AXIS = 40;

// In pixels. Horizontal bars too many for the held height take the room that their labels need.
export function chartHeight(chart: Chart, size: ChartSize): number {
    const held = CHART_HEIGHT[size];
    const height = chart.type === 'bar' && chart.horizontal ? Math.max(held, chart.labels.length * ROW + AXIS) : held;
    return Math.min(chart.maxHeight ?? height, height);
}

// How a chart writes its labels and values: short on its axis, and with the year in its tooltip and its table.
export type ChartFormats = {
    label: (label: unknown) => string;
    longLabel: (label: unknown) => string;
    value: (value: unknown) => string;
    number: (value: unknown) => string;
};

export function chartFormats(
    chart: Pick<Chart, 'interval' | 'yAxis' | 'locale'>,
    page: { locale: string; timeZone: string },
): ChartFormats {
    const { interval, yAxis } = chart;
    const locale = chart.locale ?? page.locale;
    const { timeZone } = page;
    return {
        label: (label) => formatBucket(String(label), { interval, locale, timeZone }),
        longLabel: (label) => formatBucket(String(label), { interval, locale, timeZone, style: 'long' }),
        value: (value) => formatNumber(value, { locale, ...yAxis }) ?? String(value ?? ''),
        number: (value) => formatNumber(value, { locale }) ?? String(value ?? ''),
    };
}

// Short on the chart's axis, and with its year in the tooltip and the table.
type BucketStyle = 'short' | 'long';

// The locale and the time zone default to the browser's.
type BucketOptions = {
    interval?: Interval | null;
    locale?: string;
    timeZone?: string;
    style?: BucketStyle;
};

// The server sends a trend's bucket as ISO 8601 text: its first day, as `2026-12-03`, for a day, a week, a month or a
// year, which shows as the calendar day it names; or its first moment in UTC, as `2026-12-03T10:00:00Z`, for an hour or a
// minute, which shows in the time zone. A label of a chart that isn't a trend stays as it is.
export function formatBucket(label: string, { interval, locale, timeZone, style = 'short' }: BucketOptions): string {
    if (!interval) return label;
    const moment = interval === 'hour' || interval === 'minute';
    const valid = moment ? /^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z$/.test(label) : /^\d{4}-\d{2}-\d{2}$/.test(label);
    const date = new Date(moment ? label : `${label}T00:00:00Z`);
    if (!valid || Number.isNaN(date.getTime())) return label;
    const long = style === 'long';
    const options: Record<Interval, Intl.DateTimeFormatOptions> = {
        minute: long ? { dateStyle: 'medium', timeStyle: 'short' } : { hour: 'numeric', minute: '2-digit' },
        hour: long ? { dateStyle: 'medium', timeStyle: 'short' } : { month: 'short', day: 'numeric', hour: 'numeric' },
        day: long ? { dateStyle: 'medium' } : { month: 'short', day: 'numeric' },
        week: long ? { dateStyle: 'medium' } : { month: 'short', day: 'numeric' },
        month: { month: long ? 'long' : 'short', year: 'numeric' },
        year: { year: 'numeric' },
    };
    return new Intl.DateTimeFormat(locale, { ...options[interval], timeZone: moment ? timeZone : 'UTC' }).format(date);
}

// Whether the bucket is still in progress, as today's is: the last one of a partial trend.
export function isPartialBucket(chart: Chart, index: number): boolean {
    return Boolean(chart.partial) && index === chart.labels.length - 1;
}

// The signed percentage that a stat shows, such as `+12%`. Null when there was nothing to compare with.
export function comparisonChange(
    comparison: StatComparison,
    { locale }: { locale?: string } = {},
): { text: string; direction: 'up' | 'down' | 'flat' } | null {
    if (comparison.change === null) return null;
    const text = new Intl.NumberFormat(locale, {
        style: 'percent',
        signDisplay: 'exceptZero',
        maximumFractionDigits: 1,
    }).format(comparison.change);
    const direction = comparison.change > 0 ? 'up' : comparison.change < 0 ? 'down' : 'flat';
    return { text, direction };
}

// A stat's range as the contract writes it: the last days, as `30d`, the month so far, `mtd`, or the year so far, `ytd`.
function rangeOf(range: StatRange): { days: number } | 'month' | 'year' | null {
    if (range === 'mtd') return 'month';
    if (range === 'ytd') return 'year';
    const days = /^([1-9]\d*)d$/.exec(range);
    return days ? { days: Number(days[1]) } : null;
}

type Message = { key: MessageKey; replacements: Replacements };

// What a stat's range reads as in its picker. Null for text that isn't a range.
export function statRangeMessage(range: StatRange): Message | null {
    const of = rangeOf(range);
    if (of === 'month') return { key: 'widgets.stats.ranges.month_to_date', replacements: {} };
    if (of === 'year') return { key: 'widgets.stats.ranges.year_to_date', replacements: {} };
    return of && { key: 'widgets.stats.ranges.days', replacements: { count: of.days } };
}

// How a stat's comparison reads: against as many days before its own, or under a range of the month or the year so far,
// against the same stretch of the month or the year before.
export function comparisonMessage(comparison: StatComparison, range?: StatRange): Message {
    const of = range ? rangeOf(range) : null;
    if (of === 'month') return { key: 'widgets.stats.compared_month', replacements: {} };
    if (of === 'year') return { key: 'widgets.stats.compared_year', replacements: {} };
    return { key: 'widgets.stats.compared', replacements: { count: comparison.days } };
}
