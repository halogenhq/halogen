import { chartColor, formatNumber, trim, type Chart } from '@halogenhq/core';
import { formatBucket, isChartEmpty, isPartialBucket } from '@halogenhq/core/chart';
import { ChevronDownIcon } from 'lucide-react';
import { useCallback, useMemo, type CSSProperties, type ReactNode } from 'react';
import { BrowserSuspense } from '@/components/suspense';
import { Button } from '@/components/patterns/button';
import { EmptyState } from '@/components/patterns/empty-state';
import { Skeleton } from '@/components/ui/skeleton';
import { ScrollArea } from '@/components/ui/scroll-area';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { CHART_HEIGHT, type ChartSize } from '@/components/widgets/chart-size';
import { WidgetEmptyStateView } from '@/components/widgets/stats-overview';
import { WidgetSelect } from '@/components/widgets/widget-select';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

type ControlsProps = {
    data: Chart;
    // The query string carries the chart's filter under it, as `growth[filter]=yearly`.
    name: string;
    // Picking another filter reloads it alone.
    prop: string;
    heading?: string | null;
    open: boolean;
    onOpenChange: (open: boolean) => void;
};

// The chart's filter and its toggle, at the end of its title's line.
export function ChartControls({ data, name, prop, heading, open, onOpenChange }: ControlsProps) {
    const t = useTranslator();
    return (
        <>
            {data.filter && (
                <WidgetSelect
                    label={trim(t('widgets.chart.filter', { heading: heading ?? '' }))}
                    reload={{ name, prop }}
                    queryKey="filter"
                    value={data.filter.value}
                    items={data.filter.options.map((option) => ({ value: option.value, label: option.label }))}
                />
            )}
            {data.collapsible && (
                <Button
                    variant="ghost"
                    size="icon-sm"
                    aria-expanded={open}
                    onClick={() => onOpenChange(!open)}
                    aria-label={trim(
                        t(open ? 'widgets.chart.collapse' : 'widgets.chart.expand', { heading: heading ?? '' }),
                    )}
                >
                    <ChevronDownIcon aria-hidden className={open ? 'rotate-180' : undefined} />
                </Button>
            )}
        </>
    );
}

// What a chart's card shows beside its title: its legend, which leaves the drawing its height, then the toggle of its
// values and the controls of a chart that has some.
export function ChartTools({
    data,
    heading,
    shown = true,
    withData,
    onWithData,
    colorsGroups = false,
    controls,
}: {
    data: Chart;
    heading?: string | null;
    shown?: boolean;
    withData: boolean;
    onWithData: (withData: boolean) => void;
    colorsGroups?: boolean;
    controls?: ReactNode;
}) {
    const t = useTranslator();
    const draws = shown && !isChartEmpty(data);
    return (
        <>
            {draws && (
                <div className="order-last basis-full empty:hidden @lg:order-none @lg:min-w-48 @lg:flex-1">
                    <ChartKey data={data} heading={heading} colorsGroups={colorsGroups} />
                </div>
            )}
            <div className="ms-auto -me-2 flex shrink-0 items-center gap-1 empty:hidden">
                {draws && (
                    <Button variant="ghost" size="sm" aria-expanded={withData} onClick={() => onWithData(!withData)}>
                        {t(withData ? 'widgets.chart.hide_data' : 'widgets.chart.data')}
                    </Button>
                )}
                {controls}
            </div>
        </>
    );
}

type Props = {
    data: Chart;
    heading?: string | null;
    size?: ChartSize;
    // One series over the groups of a column, rather than over time, colours each group's bar, as a pie its slices.
    colorsGroups?: boolean;
    // Whether the values show under the drawing. The toggle and the legend are on the title's line.
    withData?: boolean;
};

// Its table of values is assistive technology's way to what the drawing shows, and the keyboard's to a chart that has no
// categories to step through.
export function ChartWidget({ data, heading, size = 'regular', colorsGroups = false, withData = false }: Props) {
    const t = useTranslator();
    if (isChartEmpty(data)) {
        return data.emptyState ? (
            <WidgetEmptyStateView state={data.emptyState} />
        ) : (
            <EmptyState size="compact" title={t('widgets.empty')} titleAs="p" />
        );
    }
    // Many rows scroll here, rather than stretch the widgets beside the chart.
    const values = (
        <ScrollArea
            role="group"
            aria-label={t('widgets.chart.values', { heading: heading || t('widgets.chart.unnamed') })}
            className="flex max-h-64 flex-col"
        >
            {data.type === 'scatter' || data.type === 'bubble' ? (
                <PointsTable data={data} caption={heading} />
            ) : (
                <DataTable data={data} caption={heading} />
            )}
        </ScrollArea>
    );
    return (
        <div className="flex flex-col gap-3">
            <Figure data={data} heading={heading} size={size} colorsGroups={colorsGroups} />
            {withData && values}
        </div>
    );
}

// Upright bars that stand on one base line say their totals, so they need no axis of values.
export function saysTotals(data: Chart): boolean {
    return data.type === 'bar' && !data.horizontal && (data.datasets.length === 1 || Boolean(data.stacked));
}

// The legend of a chart with several series, or of a pie's slices, in the order of their declaration.
export function ChartKey({
    data,
    heading,
    colorsGroups = false,
}: {
    data: Chart;
    heading?: string | null;
    colorsGroups?: boolean;
}) {
    const t = useTranslator();
    const format = useFormats(data);
    const names = isSliced(data) ? data.labels.map(format.longLabel) : data.datasets.map(({ label }) => label);
    if (names.length < 2 && !isSliced(data)) return null;
    const { marks } = chartMarks(data, colorsGroups);
    return (
        <ul
            aria-label={t('widgets.chart.legend', { heading: heading || t('widgets.chart.unnamed') })}
            className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-muted-foreground"
        >
            {names.map((name, index) => (
                <li key={index} className="flex items-center gap-1.5">
                    <span aria-hidden="true" className="size-2 rounded-[2px]" style={{ background: marks[index] }} />
                    {name}
                </li>
            ))}
        </ul>
    );
}

// How the chart writes its labels and values: short on its axis, and with the year in its tooltip and its table.
export type ChartFormats = {
    label: (label: unknown) => string;
    longLabel: (label: unknown) => string;
    value: (value: unknown) => string;
    number: (value: unknown) => string;
};

function useFormats(data: Chart): ChartFormats {
    const pageLocale = useFormattingLocale();
    const locale = data.locale ?? pageLocale;
    const timeZone = useTimeZone();
    const { interval, yAxis } = data;
    return useMemo(
        () => ({
            label: (label) => formatBucket(String(label), { interval, locale, timeZone }),
            longLabel: (label) => formatBucket(String(label), { interval, locale, timeZone, style: 'long' }),
            value: (value) => formatNumber(value, { locale, ...yAxis }) ?? String(value ?? ''),
            number: (value) => formatNumber(value, { locale }) ?? String(value ?? ''),
        }),
        [interval, yAxis, locale, timeZone],
    );
}

// It measures its card, so the server's page holds its place and its table.
const ChartDrawing = lazyExport(chunks.chartDrawing, 'ChartDrawing');

function isSliced(data: Chart): boolean {
    return data.type === 'pie' || data.type === 'doughnut' || data.type === 'polarArea';
}

// Each dataset's colour, its own or the palette's next, or a colour for each label: a pie's slices, and the groups of a
// column that one series counts, rather than buckets of time.
export function chartMarks(data: Chart, colorsGroups: boolean): { groups: boolean; marks: string[] } {
    const groups =
        colorsGroups && data.type === 'bar' && !data.interval && data.datasets.length === 1 && !data.datasets[0].color;
    return {
        groups,
        marks:
            isSliced(data) || groups
                ? data.labels.map((_, index) => chartColor(null, index))
                : data.datasets.map((dataset, index) => chartColor(dataset.color, index)),
    };
}

// The height that a horizontal bar's label needs, and the value axis under the bars.
const ROW = 20;
const AXIS = 40;

// Horizontal bars too many for the held height take the room that their labels need.
function box(data: Chart, size: ChartSize): CSSProperties {
    const held = CHART_HEIGHT[size];
    const height = data.type === 'bar' && data.horizontal ? Math.max(held, data.labels.length * ROW + AXIS) : held;
    return { blockSize: `${Math.min(data.maxHeight ?? height, height)}px` };
}

function Figure({
    data,
    heading,
    size,
    colorsGroups,
}: Required<Omit<Props, 'heading' | 'withData'>> & Pick<Props, 'heading'>) {
    const t = useTranslator();
    const format = useFormats(data);
    const { groups, marks } = useMemo(() => chartMarks(data, colorsGroups), [data, colorsGroups]);
    const partial = useCallback((row: number) => isPartialBucket(data, row), [data]);
    const name = heading || t('widgets.chart.unnamed');
    return (
        <div style={box(data, size)}>
            <BrowserSuspense fallback={<Skeleton className="size-full" />}>
                <ChartDrawing
                    data={data}
                    name={name}
                    groups={groups}
                    marks={marks}
                    format={format}
                    partial={partial}
                    withTotals={size === 'band' && saysTotals(data)}
                />
            </BrowserSuspense>
        </div>
    );
}

// The bucket still in progress is said so. A pie, a doughnut and a polar area show their first dataset alone.
function DataTable({ data, caption }: { data: Chart; caption?: string | null }) {
    const t = useTranslator();
    const format = useFormats(data);
    const datasets = isSliced(data) ? data.datasets.slice(0, 1) : data.datasets;
    return (
        <Table>
            {caption && <caption className="sr-only">{caption}</caption>}
            <TableHeader>
                <TableRow>
                    <TableHead scope="col">{t('widgets.chart.label')}</TableHead>
                    {datasets.map((dataset, index) => (
                        <TableHead key={index} scope="col" className="text-end">
                            {dataset.label}
                        </TableHead>
                    ))}
                </TableRow>
            </TableHeader>
            <TableBody>
                {data.labels.map((label, row) => (
                    <TableRow key={row}>
                        <TableHead scope="row" className="font-normal">
                            {isPartialBucket(data, row)
                                ? t('widgets.chart.partial', { label: format.longLabel(label) })
                                : format.longLabel(label)}
                        </TableHead>
                        {datasets.map((dataset, index) => (
                            <TableCell key={index} className="text-end tabular-nums">
                                {format.value(dataset.data?.[row])}
                            </TableCell>
                        ))}
                    </TableRow>
                ))}
            </TableBody>
        </Table>
    );
}

function PointsTable({ data, caption }: { data: Chart; caption?: string | null }) {
    const t = useTranslator();
    const format = useFormats(data);
    const bubble = data.type === 'bubble';
    return (
        <Table>
            {caption && <caption className="sr-only">{caption}</caption>}
            <TableHeader>
                <TableRow>
                    <TableHead scope="col">{t('widgets.chart.dataset')}</TableHead>
                    <TableHead scope="col" className="text-end">
                        {t('widgets.chart.x')}
                    </TableHead>
                    <TableHead scope="col" className="text-end">
                        {t('widgets.chart.y')}
                    </TableHead>
                    {bubble && (
                        <TableHead scope="col" className="text-end">
                            {t('widgets.chart.size')}
                        </TableHead>
                    )}
                </TableRow>
            </TableHeader>
            <TableBody>
                {data.datasets.flatMap((dataset, index) =>
                    (dataset.points ?? []).map((point, row) => (
                        <TableRow key={`${index}-${row}`}>
                            <TableHead scope="row" className="font-normal">
                                {dataset.label}
                            </TableHead>
                            <TableCell className="text-end tabular-nums">{format.number(point.x)}</TableCell>
                            <TableCell className="text-end tabular-nums">{format.value(point.y)}</TableCell>
                            {bubble && (
                                <TableCell className="text-end tabular-nums">{format.number(point.r)}</TableCell>
                            )}
                        </TableRow>
                    )),
                )}
            </TableBody>
        </Table>
    );
}
