// `@halogenhq/core/chart`: how a chart widget reads its buckets and comparisons. Only a renderer's widgets import it, so
// it is an entry of its own, which the panel's shell leaves out.
import type { Chart, Interval, StatComparison } from './contract.gen';

export function isChartEmpty(chart: Chart): boolean {
    const points = chart.type === 'scatter' || chart.type === 'bubble';
    return points
        ? chart.datasets.every((dataset) => (dataset.points ?? []).length === 0)
        : chart.labels.length === 0 || chart.datasets.every((dataset) => (dataset.data ?? []).length === 0);
}

// Short on the chart's axis, and with its year in the tooltip and the table.
export type BucketStyle = 'short' | 'long';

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
