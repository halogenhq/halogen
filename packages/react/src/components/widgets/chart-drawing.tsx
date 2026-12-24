import { CHART_LABELS_HOOK, type Chart as ChartData } from '@halogenhq/core';
import type { ReactElement, ReactNode } from 'react';
import {
    Area,
    AreaChart,
    Bar,
    BarChart,
    BarStack,
    CartesianGrid,
    ComposedChart,
    Dot,
    LabelList,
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
    Text,
    useChartWidth,
    XAxis,
    YAxis,
    ZAxis,
    type DotItemDotProps,
    type PieLabelRenderProps,
    type TooltipContentProps,
    type BaseTickContentProps,
} from 'recharts';
import { ChartContainer, ChartTooltip, ChartTooltipContent, type ChartConfig } from '@/components/ui/chart';
import type { ChartFormats } from '@/components/widgets/chart';
import { useDirection, useTranslator } from '@/lib/i18n';

type Props = {
    data: ChartData;
    name: string;
    // One series over the groups of a column colours each group's bar.
    groups: boolean;
    marks: string[];
    format: ChartFormats;
    // The widget says which bucket is still in progress, so that this chunk shares no module with the chart's.
    partial: (row: number) => boolean;
    // Whether the bars say their totals above them, in place of an axis of values (`saysTotals`).
    withTotals?: boolean;
};

// The registry's chart of each of the schema's types.
export function ChartDrawing(props: Props) {
    switch (props.data.type) {
        case 'pie':
        case 'doughnut':
        case 'polarArea':
            return <Sliced {...props} />;
        case 'scatter':
        case 'bubble':
            return <Points {...props} />;
        case 'radar':
            return <Spokes {...props} />;
        default:
            return <Cartesian {...props} />;
    }
}

// The registry takes the outline off the drawing, which the keyboard reaches.
function Container({ config, children }: { config: ChartConfig; children: ReactElement }) {
    return (
        <ChartContainer
            config={config}
            className="aspect-auto size-full rounded-md has-focus-visible:ring-2 has-focus-visible:ring-ring"
        >
            {children}
        </ChartContainer>
    );
}

// SVG anchors a text by the direction it inherits, and Recharts places its labels for this one.
const LTR = { direction: 'ltr' } as const;
// The widest bar, in pixels, so that few of them across a wide card stay bars rather than blocks.
const BAR = 64;

// The arrow keys step through a chart's categories. A chart without them is a picture, whose values the table lists.
const PICTURE = { ...LTR, accessibilityLayer: false, role: 'img' } as const;

// Room for the half of the last label, and of the highest value's, past the drawing.
const marginOf = (rtl: boolean) => ({ top: 12, [rtl ? 'left' : 'right']: 12 });

// Room for a line of text around the slices, 20 px out, where Recharts writes their values.
const SLICES_MARGIN = { top: 28, bottom: 28, left: 28, right: 28 };

type Row = { row: number; fill?: string } & Record<string, number | string | undefined>;
type Item = TooltipContentProps['payload'][number];

const pointOf = (item: Item) => item.payload as Row;
const seriesKey = (index: number) => `series${index}`;
const TOTAL = 'total';
const progressKey = (index: number) => `progress${index}`;

function seriesConfig(data: ChartData): ChartConfig {
    return Object.fromEntries(
        data.datasets.flatMap(({ label }, index) => [
            [seriesKey(index), { label }],
            [progressKey(index), { label }],
        ]),
    );
}

type TipProps = TooltipContentProps & {
    title?: (point: Row) => ReactNode;
    value: (item: Item) => string;
    nameKey?: string;
};

// The registry's tooltip, with the values written in the chart's format.
function Tip({ active, payload, label, title, value, nameKey }: TipProps) {
    return (
        <ChartTooltipContent
            active={active}
            label={label}
            nameKey={nameKey}
            hideLabel={!title}
            labelFormatter={(_, [item]) => title?.(pointOf(item))}
            payload={payload.map((item) => ({ ...item, value: value(item) }))}
        />
    );
}

// Recharts 3.8 names a label's group otherwise than the registry's selector, which would colour it.
const TICK = { fill: 'var(--muted-foreground)' };
const LABEL = { [CHART_LABELS_HOOK]: '' };

// A category's label. One beside horizontal bars takes up to half the chart, and the tooltip and the table have it whole.
function CategoryLabel({ text, fitted = false, ...props }: BaseTickContentProps & { text: string; fitted?: boolean }) {
    const width = useChartWidth();
    return (
        <Text
            {...props}
            {...LABEL}
            {...TICK}
            width={fitted && width ? width / 2 : undefined}
            maxLines={1}
            breakAll={fitted}
        >
            {text}
        </Text>
    );
}

// Lines, areas and bars over the chart's labels. The value axis sits at the inline start, so a right-to-left page draws
// its first label on the right. The bucket still in progress has a figure that isn't final: its bar is paler, and the
// line that leads to it dashed, to a hollow dot, over no fill.
function Cartesian({ data, name, groups, marks, format, partial, withTotals = false }: Props) {
    const t = useTranslator();
    const rtl = useDirection() === 'rtl';
    const bars = data.type === 'bar';
    const horizontal = bars && Boolean(data.horizontal);
    const stacked = Boolean(data.stacked) && data.datasets.length > 1;
    const last = data.labels.length - 1;
    // A line changes its stroke only between series, so its last stretch is a series of its own.
    const splits = !bars && partial(last);
    const rows = data.labels.map((_, row) => {
        const values: Row = { row };
        if (groups) values.fill = marks[row];
        if (bars && partial(row)) values.fillOpacity = 0.45;
        for (const [index, dataset] of data.datasets.entries()) {
            if (!splits || row < last) values[seriesKey(index)] = dataset.data?.[row] ?? (withTotals ? 0 : undefined);
            if (splits && row >= last - 1) values[progressKey(index)] = dataset.data?.[row];
        }
        if (withTotals) values[TOTAL] = data.datasets.reduce((sum, dataset) => sum + (dataset.data?.[row] ?? 0), 0);
        return values;
    });
    const title = ({ row }: Row) => {
        const label = format.longLabel(data.labels[row]);
        return partial(row) ? t('widgets.chart.partial', { label }) : label;
    };
    const quiet = { tickLine: false, axisLine: false, tickMargin: 8, tick: TICK };
    const category = {
        ...quiet,
        type: 'category',
        dataKey: 'row',
        tickFormatter: (row: number) => format.label(data.labels[row]),
        tick: (props: BaseTickContentProps) => (
            <CategoryLabel {...props} text={format.label(data.labels[props.payload.value])} fitted={horizontal} />
        ),
    } as const;
    const totals = rows.map((_, row) => {
        const all = data.datasets.map((dataset) => dataset.data?.[row] ?? 0);
        return stacked ? all.reduce((sum, value) => sum + value, 0) : Math.max(...all);
    });
    const values = {
        ...quiet,
        type: 'number',
        tickFormatter: format.value,
        allowDecimals: false,
        // Three lines are enough to read a value from. Recharts would fill them with whole numbers above a highest of one.
        tickCount: Math.min(3, Math.max(2, Math.ceil(Math.max(...totals)) + 1)),
    } as const;
    const side = rtl ? 'right' : 'left';
    const frame = (
        <>
            {!withTotals && <CartesianGrid vertical={horizontal} horizontal={!horizontal} />}
            {withTotals ? (
                <>
                    <XAxis {...category} reversed={rtl} minTickGap={8} axisLine={{ stroke: 'var(--border)' }} />
                    <YAxis {...values} orientation={side} hide />
                </>
            ) : horizontal ? (
                <>
                    <XAxis {...values} reversed={rtl} />
                    <YAxis {...category} orientation={side} width="auto" minTickGap={0} />
                </>
            ) : (
                <>
                    <XAxis {...category} reversed={rtl} minTickGap={24} />
                    <YAxis {...values} orientation={side} width="auto" />
                </>
            )}
            <ChartTooltip
                isAnimationActive={false}
                content={({ payload, ...props }: TooltipContentProps) => (
                    <Tip
                        {...props}
                        // Both parts of a line hold the point where they meet.
                        payload={payload.filter(
                            (item) =>
                                item.dataKey !== TOTAL &&
                                (!String(item.dataKey).startsWith('progress') || pointOf(item).row === last),
                        )}
                        title={title}
                        value={(item) => format.value(item.value)}
                    />
                )}
            />
        </>
    );
    const chart = { ...LTR, data: rows, 'aria-label': name, margin: marginOf(rtl) };
    if (withTotals) {
        return (
            <Container config={seriesConfig(data)}>
                <ComposedChart {...chart} margin={{ top: 20 }}>
                    {frame}
                    {data.datasets.map((_, index) => (
                        <Bar
                            key={index}
                            dataKey={seriesKey(index)}
                            stackId="totals"
                            fill={marks[index]}
                            stroke="var(--card)"
                            strokeWidth={2}
                            radius={4}
                            maxBarSize={56}
                            isAnimationActive={false}
                        />
                    ))}
                    {/* The totals stand on a line that isn't drawn, as a bar of none has no label. */}
                    <Line
                        dataKey={TOTAL}
                        stroke="none"
                        dot={false}
                        activeDot={false}
                        tooltipType="none"
                        legendType="none"
                        isAnimationActive={false}
                    >
                        <LabelList
                            position="top"
                            offset={6}
                            formatter={(value: unknown) => format.value(value)}
                            className="fill-foreground text-xs font-medium"
                        />
                    </Line>
                </ComposedChart>
            </Container>
        );
    }
    if (bars) {
        const drawn = data.datasets.map((_, index) => (
            <Bar
                key={index}
                dataKey={seriesKey(index)}
                fill={marks[index]}
                radius={stacked ? 0 : 4}
                maxBarSize={BAR}
                isAnimationActive={false}
            />
        ));
        return (
            <Container config={seriesConfig(data)}>
                <BarChart {...chart} layout={horizontal ? 'vertical' : 'horizontal'} stackOffset="sign">
                    {frame}
                    {stacked ? <BarStack radius={4}>{drawn}</BarStack> : drawn}
                </BarChart>
            </Container>
        );
    }
    const curve = ({ linear: 'linear', smooth: 'monotone', step: 'step' } as const)[data.curve ?? 'linear'];
    const parts = data.datasets.flatMap((_, index) => {
        const shared = { type: curve, stroke: marks[index], fill: marks[index], isAnimationActive: false } as const;
        const whole = { ...shared, dataKey: seriesKey(index), dot: rows.length === 1 };
        const progress = {
            ...shared,
            dataKey: progressKey(index),
            strokeDasharray: '4 4',
            legendType: 'none',
            dot: ({ cx, cy, index: at, key }: DotItemDotProps) =>
                at === last && (
                    <Dot key={key} cx={cx} cy={cy} r={4} fill="var(--card)" stroke={marks[index]} strokeWidth={2} />
                ),
        } as const;
        return { whole, progress };
    });
    if (data.type === 'area') {
        return (
            <Container config={seriesConfig(data)}>
                <AreaChart {...chart}>
                    {frame}
                    {parts.map(({ whole }) => (
                        <Area
                            key={whole.dataKey}
                            {...whole}
                            fillOpacity={0.4}
                            stackId={stacked ? 'whole' : undefined}
                        />
                    ))}
                    {splits &&
                        parts.map(({ progress }) => (
                            <Area
                                key={progress.dataKey}
                                {...progress}
                                fillOpacity={0}
                                stackId={stacked ? 'progress' : undefined}
                            />
                        ))}
                </AreaChart>
            </Container>
        );
    }
    return (
        <Container config={seriesConfig(data)}>
            <LineChart {...chart}>
                {frame}
                {parts.map(({ whole }) => (
                    <Line key={whole.dataKey} {...whole} strokeWidth={2} />
                ))}
                {splits && parts.map(({ progress }) => <Line key={progress.dataKey} {...progress} strokeWidth={2} />)}
            </LineChart>
        </Container>
    );
}

// The radar's rings and spokes, without the values along them.
function Spokes({ data, name, marks, format }: Props) {
    const rows = data.labels.map((_, row): Row => ({
        row,
        ...Object.fromEntries(data.datasets.map((dataset, index) => [seriesKey(index), dataset.data?.[row]])),
    }));
    return (
        <Container config={seriesConfig(data)}>
            <RadarChart {...LTR} data={rows} aria-label={name}>
                <PolarGrid />
                <PolarAngleAxis
                    dataKey="row"
                    tick={(props: BaseTickContentProps) => (
                        <CategoryLabel {...props} text={format.label(data.labels[props.payload.value])} />
                    )}
                />
                <ChartTooltip
                    isAnimationActive={false}
                    content={(props: TooltipContentProps) => (
                        <Tip
                            {...props}
                            title={({ row }) => format.longLabel(data.labels[row])}
                            value={(item) => format.value(item.value)}
                        />
                    )}
                />
                {data.datasets.map((_, index) => (
                    <Radar
                        key={index}
                        dataKey={seriesKey(index)}
                        stroke={marks[index]}
                        fill={marks[index]}
                        fillOpacity={0.2}
                        isAnimationActive={false}
                    />
                ))}
            </RadarChart>
        </Container>
    );
}

// A pie, a doughnut and a polar area draw their first dataset, a slice for each label. A polar area's slices are as wide
// as each other and as long as their value.
function Sliced({ data, name, marks, format }: Props) {
    const values = data.labels.map((_, row) => data.datasets[0]?.data?.[row] ?? 0);
    const largest = Math.max(...values, 0) || 1;
    const polar = data.type === 'polarArea';
    const slices = values.map((value, row) => ({
        slice: `slice${row}`,
        row,
        value: polar ? 1 : value,
        fill: marks[row],
    }));
    const config = Object.fromEntries(
        slices.map(({ slice, row }) => [slice, { label: format.longLabel(data.labels[row]) }]),
    );
    return (
        <Container config={config}>
            <PieChart {...PICTURE} aria-label={name} margin={SLICES_MARGIN}>
                <ChartTooltip
                    isAnimationActive={false}
                    content={(props: TooltipContentProps) => (
                        <Tip {...props} nameKey="slice" value={(item) => format.value(values[pointOf(item).row])} />
                    )}
                />
                <Pie
                    data={slices}
                    dataKey="value"
                    nameKey="slice"
                    rootTabIndex={-1}
                    innerRadius={data.type === 'doughnut' ? '60%' : 0}
                    startAngle={90}
                    endAngle={-270}
                    outerRadius={polar ? ({ row }: Row) => `${(values[row] / largest) * 100}%` : '100%'}
                    stroke="var(--card)"
                    strokeWidth={2}
                    labelLine={false}
                    // A thin slice's value would run into the next one's, and the table and the tooltip have it.
                    label={(slice: PieLabelRenderProps) =>
                        (slice.percent ?? 0) < 0.04 ? (
                            // Recharts writes anything but an element as text.
                            <g />
                        ) : (
                            <text
                                x={slice.x}
                                y={slice.y}
                                textAnchor={slice.textAnchor}
                                dominantBaseline="central"
                                className="fill-foreground text-xs font-medium"
                            >
                                {format.value(values[slice.index ?? 0])}
                            </text>
                        )
                    }
                    isAnimationActive={false}
                />
            </PieChart>
        </Container>
    );
}

// A scatter's and a bubble's points, a bubble's area as large as its size.
function Points({ data, name, marks, format }: Props) {
    const t = useTranslator();
    const rtl = useDirection() === 'rtl';
    const bubble = data.type === 'bubble';
    const axis = { type: 'number', tickLine: false, axisLine: false, tickMargin: 8, tick: TICK } as const;
    const config = {
        ...seriesConfig(data),
        x: { label: t('widgets.chart.x') },
        y: { label: t('widgets.chart.y') },
        r: { label: t('widgets.chart.size') },
    };
    return (
        <Container config={config}>
            <ScatterChart {...PICTURE} aria-label={name} margin={marginOf(rtl)}>
                <CartesianGrid />
                <XAxis {...axis} dataKey="x" reversed={rtl} tickFormatter={format.number} />
                <YAxis
                    {...axis}
                    dataKey="y"
                    orientation={rtl ? 'right' : 'left'}
                    width="auto"
                    tickFormatter={format.value}
                />
                {bubble && <ZAxis dataKey="r" domain={[0, 'dataMax']} range={[40, 640]} />}
                <ChartTooltip
                    isAnimationActive={false}
                    content={(props: TooltipContentProps) => (
                        <Tip
                            {...props}
                            title={({ row }) => data.datasets[row]?.label}
                            value={({ dataKey, value }) =>
                                dataKey === 'y' ? format.value(value) : format.number(value)
                            }
                        />
                    )}
                />
                {data.datasets.map((dataset, index) => (
                    <Scatter
                        key={index}
                        name={seriesKey(index)}
                        data={(dataset.points ?? []).map((point) => ({ ...point, row: index, fill: marks[index] }))}
                        fill={marks[index]}
                        isAnimationActive={false}
                    />
                ))}
            </ScatterChart>
        </Container>
    );
}
