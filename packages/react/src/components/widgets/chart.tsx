import {
    afterWrites,
    CHART_LABELS_HOOK,
    chartColor,
    formatNumber,
    trim,
    type Chart,
    type ChartDataset,
    type Curve,
} from '@halogenhq/core';
import { formatBucket, isChartEmpty, isPartialBucket } from '@halogenhq/core/chart';
import { router } from '@inertiajs/react';
import { ChevronDownIcon } from 'lucide-react';
import { useState, type CSSProperties } from 'react';
import {
    Area,
    AreaChart,
    Bar,
    BarChart,
    CartesianGrid,
    Cell,
    Line,
    LineChart,
    Pie,
    PieChart,
    PolarAngleAxis,
    PolarGrid,
    Radar,
    RadarChart,
    Scatter,
    ScatterChart,
    XAxis,
    YAxis,
    ZAxis,
    type TextProps,
} from 'recharts';
import { disclosureToggle } from '@/components/fields/control-state';
import { Button } from '@/components/ui/button';
import {
    ChartContainer,
    ChartLegend,
    ChartLegendContent,
    ChartTooltip,
    ChartTooltipContent,
    type ChartConfig,
} from '@/components/ui/chart';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { WidgetEmptyStateView } from '@/components/widgets/stats-overview';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useDirection, useTranslator } from '@/lib/i18n';
import { fieldSurface } from '@/components/fields/control-state';
import { cn } from '@/lib/cn';

type Props = {
    data: Chart;
    /** The widget's name, under which the query string carries the chart's filter, as `growth[filter]=yearly`. */
    name: string;
    /** The page prop that holds the chart, which picking another filter reloads alone. */
    prop: string;
    heading?: string | null;
};

/**
 * A chart widget's chart, drawn with Recharts through shadcn's chart, with its filter and its collapse, and its values
 * as a table under a disclosure, which is what assistive technology reads: the drawing itself is hidden from it. A
 * chart without values shows its empty state.
 */
export function ChartWidget({ data, name, prop, heading }: Props) {
    const t = useTranslator();
    const [open, setOpen] = useState(true);
    const controls = data.filter || data.collapsible;
    return (
        <div className="flex flex-col gap-3">
            {controls && (
                <div className="flex flex-wrap items-center justify-end gap-2">
                    {data.filter && <Filter data={data} name={name} prop={prop} heading={heading} />}
                    {data.collapsible && (
                        <Button
                            variant="ghost"
                            size="sm"
                            className={disclosureToggle}
                            aria-expanded={open}
                            onClick={() => setOpen(!open)}
                            aria-label={trim(
                                t(open ? 'widgets.chart.collapse' : 'widgets.chart.expand', {
                                    heading: heading ?? '',
                                }),
                            )}
                        >
                            <ChevronDownIcon aria-hidden className={open ? 'rotate-180' : undefined} />
                        </Button>
                    )}
                </div>
            )}
            {open && <Body data={data} heading={heading} />}
        </div>
    );
}

function Body({ data, heading }: { data: Chart; heading?: string | null }) {
    const t = useTranslator();
    if (isChartEmpty(data)) {
        return data.emptyState ? (
            <WidgetEmptyStateView state={data.emptyState} />
        ) : (
            <p className="py-8 text-center text-sm text-muted-foreground">{t('widgets.empty')}</p>
        );
    }
    return (
        <>
            <div aria-hidden>
                <Drawing data={data} />
            </div>
            <details className="text-sm">
                <summary className="cursor-pointer text-muted-foreground">{t('widgets.chart.data')}</summary>
                {data.type === 'scatter' || data.type === 'bubble' ? (
                    <PointsTable data={data} caption={heading} />
                ) : (
                    <DataTable data={data} caption={heading} />
                )}
            </details>
        </>
    );
}

/**
 * The chart's filter, whose options the server lists: picking one reloads the chart's prop alone with the option in
 * the query string, once no save is in flight, so that the reload never races a save for its toast.
 */
function Filter({ data, name, prop, heading }: Props) {
    const t = useTranslator();
    const filter = data.filter!;
    const [picked, setPicked] = useState<string | null>(null);
    const items = filter.options.map((option) => ({ value: option.value, label: option.label }));
    const pick = async (value: string | null) => {
        if (!value || value === filter.value) return;
        setPicked(value);
        await afterWrites();
        router.reload({ only: [prop], data: { [name]: { filter: value } }, onFinish: () => setPicked(null) });
    };
    return (
        <Select items={items} value={picked ?? filter.value} onValueChange={pick}>
            <SelectTrigger
                aria-label={trim(t('widgets.chart.filter', { heading: heading ?? '' }))}
                size="sm"
                className={cn('w-auto min-w-36', fieldSurface)}
            >
                <SelectValue />
            </SelectTrigger>
            <SelectContent>
                {items.map((item) => (
                    <SelectItem key={item.value} value={item.value}>
                        {item.label}
                    </SelectItem>
                ))}
            </SelectContent>
        </Select>
    );
}

/**
 * The chart's formatters: of its bucket labels, short on the axis and long elsewhere, of its values, in its `yAxis`
 * format, and of a scatter's other coordinates, in the chart's own locale or else the page's formatting locale.
 */
function useFormats(data: Chart) {
    const pageLocale = useFormattingLocale();
    const locale = data.locale ?? pageLocale;
    const timeZone = useTimeZone();
    return {
        label: (label: unknown) => formatBucket(String(label), data.interval, { locale, timeZone }),
        longLabel: (label: unknown) => formatBucket(String(label), data.interval, { locale, timeZone, style: 'long' }),
        value: (value: unknown) => formatNumber(value, data.yAxis ?? {}, locale) ?? String(value ?? ''),
        number: (value: unknown) => formatNumber(value, {}, locale) ?? String(value ?? ''),
    };
}

/** An entry of a tooltip, as Recharts hands it to the formatter. */
type TooltipEntry = {
    value?: unknown;
    dataKey?: unknown;
    color?: string;
    payload?: { fill?: string; value?: unknown };
};

/**
 * The formatter of a chart's tooltip, as shadcn's chart documents one: each entry's color, its series' name from
 * `config`, and `value(entry)`, in the chart's format rather than the browser's.
 */
function tooltipEntry(config: ChartConfig, value: (entry: TooltipEntry) => string) {
    return function TooltipEntry(_value: unknown, name: unknown, entry: TooltipEntry) {
        const color = entry.payload?.fill ?? entry.color;
        return (
            <>
                <div
                    className="size-2.5 shrink-0 rounded-xs bg-(--color-bg)"
                    style={{ '--color-bg': color } as CSSProperties}
                />
                <div className="flex flex-1 items-center justify-between gap-2 leading-none">
                    <span className="text-muted-foreground">{config[String(name)]?.label ?? String(name)}</span>
                    <span className="font-mono font-medium text-foreground tabular-nums">{value(entry)}</span>
                </div>
            </>
        );
    };
}

/** The curve between a line's or an area's points: straight unless the chart says otherwise. */
const curves: Record<Curve, 'linear' | 'monotone' | 'step'> = { linear: 'linear', smooth: 'monotone', step: 'step' };

/** The props of the category axis's labels: the renderer contract's hook on each, which Recharts puts on the label. */
const categoryTick: TextProps & { [CHART_LABELS_HOOK]: string } = { [CHART_LABELS_HOOK]: '' };

/** The drawing's box: as tall as the chart's `maxHeight`, or its kind's own height. */
/**
 * Where a chart's axes sit in the page's direction: the value axis at the inline start, and the other axis read from
 * it, so a right-to-left page draws its first bucket on the right. Recharts takes physical sides.
 */
function useAxisSides() {
    const rtl = useDirection() === 'rtl';
    return {
        reversed: rtl,
        orientation: rtl ? ('right' as const) : ('left' as const),
        margin: rtl ? { left: 8, right: 0 } : { left: 0, right: 8 },
    };
}

function box(data: Chart, height: number): CSSProperties {
    return { blockSize: `${Math.min(data.maxHeight ?? height, height)}px` };
}

function Drawing({ data }: { data: Chart }) {
    const format = useFormats(data);
    const sides = useAxisSides();
    switch (data.type) {
        case 'pie':
        case 'doughnut':
        case 'polarArea':
            return <Slices data={data} />;
        case 'radar':
            return <RadarDrawing data={data} />;
        case 'scatter':
        case 'bubble':
            return <Points data={data} />;
    }
    const config = seriesConfig(data.datasets);
    const rows = data.labels.map((label, row) =>
        Object.fromEntries([
            ['label', label],
            ...data.datasets.map((dataset, index) => [`d${index}`, dataset.data?.[row] ?? 0]),
        ]),
    );
    const partial = (index: number) => isPartialBucket(data, index);
    const stackId = data.stacked ? 'stack' : undefined;
    const curve = curves[data.curve ?? 'linear'];
    const series = data.datasets.map((_, index) => {
        const key = `d${index}`;
        const color = `var(--color-${key})`;
        switch (data.type) {
            case 'bar':
                return (
                    <Bar
                        key={key}
                        dataKey={key}
                        fill={color}
                        stackId={stackId}
                        radius={barRadius(data, index)}
                        isAnimationActive={false}
                    >
                        {rows.map((_, row) => (
                            // The bucket still in progress is paler, as its figure isn't final.
                            <Cell key={row} fillOpacity={partial(row) ? 0.45 : 1} />
                        ))}
                    </Bar>
                );
            case 'area':
                return (
                    <Area
                        key={key}
                        dataKey={key}
                        type={curve}
                        stackId={stackId}
                        stroke={color}
                        fill={color}
                        fillOpacity={0.2}
                        dot={<PartialDot data={data} color={color} />}
                        isAnimationActive={false}
                    />
                );
            default:
                return (
                    <Line
                        key={key}
                        dataKey={key}
                        type={curve}
                        stroke={color}
                        strokeWidth={2}
                        dot={<PartialDot data={data} color={color} />}
                        isAnimationActive={false}
                    />
                );
        }
    });
    const horizontal = data.type === 'bar' && data.horizontal;
    const Cartesian = data.type === 'bar' ? BarChart : data.type === 'area' ? AreaChart : LineChart;
    const categories = {
        dataKey: 'label',
        tick: categoryTick,
        tickFormatter: format.label,
        tickLine: false,
        axisLine: false,
    };
    const values = { tickFormatter: format.value, tickLine: false, axisLine: false, allowDecimals: false };
    return (
        <ChartContainer
            config={config}
            className="aspect-auto w-full"
            style={{ ...box(data, horizontal ? 320 : 256), ...seriesColors(data.datasets) }}
        >
            <Cartesian
                data={rows}
                layout={horizontal ? 'vertical' : 'horizontal'}
                accessibilityLayer={false}
                margin={sides.margin}
            >
                <CartesianGrid vertical={horizontal} horizontal={!horizontal} />
                {horizontal ? (
                    <>
                        <XAxis type="number" {...values} reversed={sides.reversed} />
                        <YAxis type="category" {...categories} width={96} orientation={sides.orientation} />
                    </>
                ) : (
                    <>
                        <XAxis {...categories} tickMargin={8} minTickGap={24} reversed={sides.reversed} />
                        <YAxis {...values} width={48} orientation={sides.orientation} />
                    </>
                )}
                <ChartTooltip
                    content={
                        <ChartTooltipContent
                            labelFormatter={format.longLabel}
                            formatter={tooltipEntry(config, (entry) => format.value(entry.value))}
                        />
                    }
                />
                {data.datasets.length > 1 && <ChartLegend content={<ChartLegendContent />} />}
                {series}
            </Cartesian>
        </ChartContainer>
    );
}

/**
 * The corners of the bar of the series at `index`: every corner apart, and in a stack only the stack's two ends, as
 * shadcn's stacked bar chart rounds them, so that the joins between the series stay square. Recharts takes the
 * corners from the top left, clockwise.
 */
export function barRadius(data: Chart, index: number): number | [number, number, number, number] {
    const last = data.datasets.length - 1;
    if (!data.stacked || last === 0) return 4;
    const first = index === 0;
    if (!first && index !== last) return 0;
    if (data.type === 'bar' && data.horizontal) return first ? [4, 0, 0, 4] : [0, 4, 4, 0];
    return first ? [0, 0, 4, 4] : [4, 4, 0, 0];
}

/** The dot of a line or an area: only the bucket still in progress has one, hollow, as its figure isn't final. */
function PartialDot({
    data,
    color,
    cx,
    cy,
    index,
}: {
    data: Chart;
    color: string;
    cx?: number;
    cy?: number;
    index?: number;
}) {
    if (index === undefined || cx === undefined || cy === undefined || !isPartialBucket(data, index)) return <g />;
    return <circle cx={cx} cy={cy} r={4} fill="var(--card)" stroke={color} strokeWidth={2} />;
}

/** The names of the datasets, which the tooltip and the legend show. */
function seriesConfig(datasets: ChartDataset[]): ChartConfig {
    return Object.fromEntries(datasets.map((dataset, index) => [`d${index}`, { label: dataset.label }]));
}

/**
 * The marks' colours as the chart's `--color-*` properties, set on its container rather than in the config, whose
 * colours the registry's chart writes into a `<style>` element that a strict Content Security Policy blocks.
 */
function markColors(colors: string[], prefix: string): CSSProperties {
    return Object.fromEntries(colors.map((color, index) => [`--color-${prefix}${index}`, color]));
}

/** The colors of the datasets, each its own or the palette's next. */
function seriesColors(datasets: ChartDataset[]): CSSProperties {
    return markColors(
        datasets.map((dataset, index) => chartColor(dataset.color, index)),
        'd',
    );
}

/**
 * A pie, a doughnut or a polar area of the first dataset, a slice per label: a pie's and a doughnut's slices are as
 * wide as their share, and a polar area's are as wide as each other and as long as their value.
 */
function Slices({ data }: { data: Chart }) {
    const format = useFormats(data);
    const dataset = data.datasets[0];
    const config: ChartConfig = Object.fromEntries(
        data.labels.map((label, index) => [`s${index}`, { label: format.longLabel(label) }]),
    );
    const colors = markColors(
        data.labels.map((_, index) => chartColor(null, index)),
        's',
    );
    const slices = data.labels.map((label, index) => ({
        key: `s${index}`,
        label,
        value: dataset?.data?.[index] ?? 0,
        share: 1,
        fill: `var(--color-s${index})`,
    }));
    const largest = Math.max(...slices.map((slice) => slice.value), 0);
    const polar = data.type === 'polarArea';
    return (
        <ChartContainer config={config} className="mx-auto aspect-square" style={{ ...box(data, 288), ...colors }}>
            <PieChart accessibilityLayer={false}>
                <ChartTooltip
                    content={
                        <ChartTooltipContent
                            nameKey="key"
                            hideLabel
                            // A polar area's slices are drawn from their `share`, and their value is the slice's own.
                            formatter={tooltipEntry(config, (entry) => format.value(entry.payload?.value))}
                        />
                    }
                />
                <Pie
                    data={slices}
                    dataKey={polar ? 'share' : 'value'}
                    nameKey="key"
                    innerRadius={data.type === 'doughnut' ? '55%' : 0}
                    outerRadius={
                        polar
                            ? (slice: { value: number }) =>
                                  `${largest ? Math.max(slice.value / largest, 0.04) * 80 : 0}%`
                            : '80%'
                    }
                    isAnimationActive={false}
                    // The drawing is hidden from assistive technology, so its slices take no tab stop.
                    rootTabIndex={-1}
                />
                <ChartLegend content={<ChartLegendContent nameKey="key" />} />
            </PieChart>
        </ChartContainer>
    );
}

/** A radar: a spoke per label, and a polygon per dataset. */
function RadarDrawing({ data }: { data: Chart }) {
    const format = useFormats(data);
    const config = seriesConfig(data.datasets);
    const rows = data.labels.map((label, row) =>
        Object.fromEntries([
            ['label', label],
            ...data.datasets.map((dataset, index) => [`d${index}`, dataset.data?.[row] ?? 0]),
        ]),
    );
    return (
        <ChartContainer
            config={config}
            className="mx-auto aspect-square"
            style={{ ...box(data, 288), ...seriesColors(data.datasets) }}
        >
            <RadarChart data={rows} accessibilityLayer={false}>
                <ChartTooltip
                    content={
                        <ChartTooltipContent
                            labelFormatter={format.longLabel}
                            formatter={tooltipEntry(config, (entry) => format.value(entry.value))}
                        />
                    }
                />
                <PolarGrid />
                <PolarAngleAxis dataKey="label" tick={categoryTick} tickFormatter={format.label} />
                {data.datasets.map((_, index) => (
                    <Radar
                        key={index}
                        dataKey={`d${index}`}
                        stroke={`var(--color-d${index})`}
                        fill={`var(--color-d${index})`}
                        fillOpacity={0.2}
                        isAnimationActive={false}
                    />
                ))}
                {data.datasets.length > 1 && <ChartLegend content={<ChartLegendContent />} />}
            </RadarChart>
        </ChartContainer>
    );
}

/** A scatter chart of each dataset's points, or a bubble chart, whose points are as large as their size. */
function Points({ data }: { data: Chart }) {
    const format = useFormats(data);
    const sides = useAxisSides();
    const config = seriesConfig(data.datasets);
    const coordinate = (entry: TooltipEntry) =>
        entry.dataKey === 'y' ? format.value(entry.value) : format.number(entry.value);
    return (
        <ChartContainer
            config={config}
            className="aspect-auto w-full"
            style={{ ...box(data, 256), ...seriesColors(data.datasets) }}
        >
            {/* Room above the highest tick, so that a point on it shows whole: more for a bubble, which is larger. */}
            <ScatterChart accessibilityLayer={false} margin={{ ...sides.margin, top: data.type === 'bubble' ? 16 : 8 }}>
                <CartesianGrid />
                <XAxis type="number" dataKey="x" tickLine={false} axisLine={false} reversed={sides.reversed} />
                <YAxis
                    type="number"
                    dataKey="y"
                    tickLine={false}
                    axisLine={false}
                    width={48}
                    orientation={sides.orientation}
                    tickFormatter={format.value}
                />
                {data.type === 'bubble' && <ZAxis type="number" dataKey="r" range={[40, 640]} />}
                <ChartTooltip
                    content={<ChartTooltipContent hideLabel formatter={tooltipEntry(config, coordinate)} />}
                />
                {data.datasets.length > 1 && <ChartLegend content={<ChartLegendContent />} />}
                {data.datasets.map((dataset, index) => (
                    <Scatter
                        key={index}
                        name={`d${index}`}
                        data={dataset.points ?? []}
                        fill={`var(--color-d${index})`}
                        isAnimationActive={false}
                    />
                ))}
            </ScatterChart>
        </ChartContainer>
    );
}

/**
 * The chart's values: a row per label, and a column per dataset, with the bucket still in progress said so. A pie,
 * a doughnut and a polar area show their first dataset alone.
 */
function DataTable({ data, caption }: { data: Chart; caption?: string | null }) {
    const t = useTranslator();
    const format = useFormats(data);
    const slices = data.type === 'pie' || data.type === 'doughnut' || data.type === 'polarArea';
    const datasets = slices ? data.datasets.slice(0, 1) : data.datasets;
    return (
        <Table className="mt-2">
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

/** A scatter or a bubble chart's points: a row per point, with its dataset, its coordinates and its size. */
function PointsTable({ data, caption }: { data: Chart; caption?: string | null }) {
    const t = useTranslator();
    const format = useFormats(data);
    const bubble = data.type === 'bubble';
    return (
        <Table className="mt-2">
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
