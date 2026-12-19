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
    // The query string carries the chart's filter under it, as `growth[filter]=yearly`.
    name: string;
    // Picking another filter reloads it alone.
    prop: string;
    heading?: string | null;
    // One series over the groups of a column, rather than over time, colours each group's bar, as a pie its slices.
    colorsGroups?: boolean;
};

// Assistive technology reads the table of the values, as the drawing itself is hidden from it.
export function ChartWidget({ data, name, prop, heading, colorsGroups = false }: Props) {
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
            {open && <Body data={data} heading={heading} colorsGroups={colorsGroups} />}
        </div>
    );
}

function Body({ data, heading, colorsGroups }: { data: Chart; heading?: string | null; colorsGroups: boolean }) {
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
                <Drawing data={data} colorsGroups={colorsGroups} />
            </div>
            <details className="text-sm">
                <summary className="relative hit-area cursor-pointer text-muted-foreground">
                    {t('widgets.chart.data')}
                </summary>
                {data.type === 'scatter' || data.type === 'bubble' ? (
                    <PointsTable data={data} caption={heading} />
                ) : (
                    <DataTable data={data} caption={heading} />
                )}
            </details>
        </>
    );
}

// The reload waits for a save in flight, whose page would replace what loads before it.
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

function useFormats(data: Chart) {
    const pageLocale = useFormattingLocale();
    const locale = data.locale ?? pageLocale;
    const timeZone = useTimeZone();
    return {
        label: (label: unknown) => formatBucket(String(label), { interval: data.interval, locale, timeZone }),
        longLabel: (label: unknown) =>
            formatBucket(String(label), { interval: data.interval, locale, timeZone, style: 'long' }),
        value: (value: unknown) => formatNumber(value, { locale, ...data.yAxis }) ?? String(value ?? ''),
        number: (value: unknown) => formatNumber(value, { locale }) ?? String(value ?? ''),
    };
}

// As Recharts hands it to the formatter.
type TooltipEntry = {
    value?: unknown;
    dataKey?: unknown;
    color?: string;
    payload?: { fill?: string; value?: unknown };
};

// Writes the value in the chart's format rather than the browser's.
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

// Straight unless the chart says otherwise.
const curves: Record<Curve, 'linear' | 'monotone' | 'step'> = { linear: 'linear', smooth: 'monotone', step: 'step' };

// Recharts puts the hook on each label.
const categoryTick: TextProps & { [CHART_LABELS_HOOK]: string } = { [CHART_LABELS_HOOK]: '' };

// The value axis sits at the inline start, so a right-to-left page draws its first bucket on the right. Recharts takes
// physical sides.
function useAxisSides() {
    const rtl = useDirection() === 'rtl';
    return {
        reversed: rtl,
        orientation: rtl ? ('right' as const) : ('left' as const),
        margin: rtl ? { left: 8, right: 0 } : { left: 0, right: 8 },
    };
}

// A legend wraps in a card narrower than its one row, rather than run past the card's edge.
const LEGEND = 'flex-wrap gap-x-4 gap-y-1';

function box(data: Chart, height: number): CSSProperties {
    return { blockSize: `${Math.min(data.maxHeight ?? height, height)}px` };
}

function Drawing({ data, colorsGroups }: { data: Chart; colorsGroups: boolean }) {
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
    const groups =
        colorsGroups && data.type === 'bar' && !data.interval && data.datasets.length === 1 && !data.datasets[0].color;
    // The tooltip's swatch takes a bar's own `fill`.
    const rows = data.labels.map((label, row) =>
        Object.fromEntries([
            ['label', label],
            ...data.datasets.map((dataset, index) => [`d${index}`, dataset.data?.[row] ?? 0]),
            ...(groups ? [['fill', `var(--color-s${row})`]] : []),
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
                            <Cell
                                key={row}
                                // Recharts lays a cell's props over its bar's, so an absent fill keeps the series' own.
                                {...(groups ? { fill: `var(--color-s${row})` } : {})}
                                fillOpacity={partial(row) ? 0.45 : 1}
                            />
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
            style={{
                ...box(data, horizontal ? 320 : 256),
                ...seriesColors(data.datasets),
                ...(groups ? labelColors(data.labels) : {}),
            }}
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
                {data.datasets.length > 1 && <ChartLegend content={<ChartLegendContent className={LEGEND} />} />}
                {series}
            </Cartesian>
        </ChartContainer>
    );
}

// In a stack only the stack's two ends are rounded, so that the joins between the series stay square. Recharts takes
// the corners from the top left, clockwise.
export function barRadius(data: Chart, index: number): number | [number, number, number, number] {
    const last = data.datasets.length - 1;
    if (!data.stacked || last === 0) return 4;
    const first = index === 0;
    if (!first && index !== last) return 0;
    if (data.type === 'bar' && data.horizontal) return first ? [4, 0, 0, 4] : [0, 4, 4, 0];
    return first ? [0, 0, 4, 4] : [4, 4, 0, 0];
}

// Only the bucket still in progress has a dot, hollow, as its figure isn't final.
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

// The tooltip and the legend show them.
function seriesConfig(datasets: ChartDataset[]): ChartConfig {
    return Object.fromEntries(datasets.map((dataset, index) => [`d${index}`, { label: dataset.label }]));
}

// Set as `--color-*` properties on the chart's container rather than in the config, whose colours the registry's chart
// writes into a `<style>` element that a strict Content Security Policy blocks.
function markColors(colors: string[], prefix: string): CSSProperties {
    return Object.fromEntries(colors.map((color, index) => [`--color-${prefix}${index}`, color]));
}

// Each its own or the palette's next.
function seriesColors(datasets: ChartDataset[]): CSSProperties {
    return markColors(
        datasets.map((dataset, index) => chartColor(dataset.color, index)),
        'd',
    );
}

function labelColors(labels: string[]): CSSProperties {
    return markColors(
        labels.map((_, index) => chartColor(null, index)),
        's',
    );
}

// A polar area's slices are as wide as each other and as long as their value.
function Slices({ data }: { data: Chart }) {
    const format = useFormats(data);
    const dataset = data.datasets[0];
    const config: ChartConfig = Object.fromEntries(
        data.labels.map((label, index) => [`s${index}`, { label: format.longLabel(label) }]),
    );
    const colors = labelColors(data.labels);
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
        <ChartContainer config={config} className="aspect-auto w-full" style={{ ...box(data, 288), ...colors }}>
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
                <ChartLegend content={<ChartLegendContent nameKey="key" className={LEGEND} />} />
            </PieChart>
        </ChartContainer>
    );
}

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
            className="aspect-auto w-full"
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
                {data.datasets.length > 1 && <ChartLegend content={<ChartLegendContent className={LEGEND} />} />}
            </RadarChart>
        </ChartContainer>
    );
}

// A bubble's points are as large as their size.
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
                {data.datasets.length > 1 && <ChartLegend content={<ChartLegendContent className={LEGEND} />} />}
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

// The bucket still in progress is said so. A pie, a doughnut and a polar area show their first dataset alone.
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
