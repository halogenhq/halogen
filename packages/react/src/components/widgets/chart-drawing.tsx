import { CHART_LABELS_HOOK, type Chart as ChartData } from '@halogenhq/core';
import type { ChartFormats } from '@halogenhq/core/chart';
import {
    cartesianShape,
    categoryRoom,
    chartSlices,
    isListed,
    markClicks,
    markUrl,
    progressKey,
    radarRows,
    seriesKey,
    TOTAL,
    type ChartRow,
    type ChartSlice,
} from '@halogenhq/core/chart-shape';
import { useState, type MouseEvent, type PointerEvent, type ReactElement, type ReactNode } from 'react';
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
    Rectangle,
    Scatter,
    ScatterChart,
    Text,
    useChartWidth,
    XAxis,
    YAxis,
    ZAxis,
    type BarShapeProps,
    type DotItemDotProps,
    type PieLabelRenderProps,
    type TooltipContentProps,
    type BaseTickContentProps,
} from 'recharts';
import { ChartContainer, ChartTooltip, ChartTooltipContent, type ChartConfig } from '@/components/ui/chart';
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
function Container({
    config,
    onPointerDown,
    children,
}: {
    config: ChartConfig;
    onPointerDown?: (event: PointerEvent) => void;
    children: ReactElement;
}) {
    return (
        <ChartContainer
            config={config}
            onPointerDown={onPointerDown}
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

type Item = TooltipContentProps['payload'][number];

const pointOf = (item: Item) => item.payload as ChartRow;

function seriesConfig(data: ChartData): ChartConfig {
    return Object.fromEntries(
        data.datasets.flatMap(({ label }, index) => [
            [seriesKey(index), { label }],
            [progressKey(index), { label }],
        ]),
    );
}

type TipProps = TooltipContentProps & {
    title?: (point: ChartRow) => ReactNode;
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

// Recharts measures a text by its `style` alone, and without one at the page's own size.
const FONT = { fontSize: '0.75rem' };

function CategoryLabel({ text, fitted = false, ...props }: BaseTickContentProps & { text: string; fitted?: boolean }) {
    const width = useChartWidth();
    return (
        <Text
            {...props}
            {...LABEL}
            {...TICK}
            style={FONT}
            width={fitted && width ? categoryRoom(width) : undefined}
            maxLines={1}
            breakAll={fitted}
        >
            {text}
        </Text>
    );
}

// What opens the records behind a bar or a slice, for the dataset at `index` over the label at `row`.
function useMarks(data: ChartData) {
    const [clicks] = useState(markClicks);
    return {
        onPointerDown: (event: PointerEvent) => clicks.press(event.pointerType),
        cursorOf: (index: number, row: number) => (markUrl(data, index, row) ? 'pointer' : undefined),
        open: (index: number) => (_: unknown, row: number, event: MouseEvent) => {
            const url = markUrl(data, index, row);
            if (url) clicks.open(url, row, event.nativeEvent);
        },
    };
}

// Lines, areas and bars over the chart's labels. The value axis sits at the inline start, so a right-to-left page draws
// its first label on the right. The line that leads to the bucket still in progress is dashed, to a hollow dot, over no
// fill.
function Cartesian({ data, name, groups, marks, format, partial, withTotals = false }: Props) {
    const t = useTranslator();
    const rtl = useDirection() === 'rtl';
    const { onPointerDown, cursorOf, open } = useMarks(data);
    const bars = data.type === 'bar';
    const last = data.labels.length - 1;
    const { rows, horizontal, stacked, splits, tickCount } = cartesianShape(data, {
        groups,
        marks,
        partial,
        withTotals,
    });
    const title = ({ row }: ChartRow) => {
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
    const values = {
        ...quiet,
        type: 'number',
        tickFormatter: format.value,
        allowDecimals: false,
        tickCount,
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
                        payload={payload.filter((item) => isListed(data, String(item.dataKey), pointOf(item).row))}
                        title={title}
                        value={(item) => format.value(item.value)}
                    />
                )}
            />
        </>
    );
    const linked = (index: number) => ({
        onClick: open(index),
        shape: (props: BarShapeProps) => <Rectangle {...props} cursor={cursorOf(index, props.originalDataIndex)} />,
    });
    const chart = { ...LTR, data: rows, 'aria-label': name, margin: marginOf(rtl) };
    if (withTotals) {
        return (
            <Container config={seriesConfig(data)} onPointerDown={onPointerDown}>
                <ComposedChart {...chart} margin={{ top: 20 }}>
                    {frame}
                    {data.datasets.map((_, index) => (
                        <Bar
                            key={index}
                            {...linked(index)}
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
                {...linked(index)}
                dataKey={seriesKey(index)}
                fill={marks[index]}
                radius={stacked ? 0 : 4}
                maxBarSize={BAR}
                isAnimationActive={false}
            />
        ));
        return (
            <Container config={seriesConfig(data)} onPointerDown={onPointerDown}>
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
    return (
        <Container config={seriesConfig(data)}>
            <RadarChart {...LTR} data={radarRows(data)} aria-label={name}>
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

function Sliced({ data, name, marks, format }: Props) {
    const { onPointerDown, cursorOf, open } = useMarks(data);
    const slices = chartSlices(data, marks);
    const config = Object.fromEntries(
        slices.map(({ slice, row }) => [slice, { label: format.longLabel(data.labels[row]) }]),
    );
    return (
        <Container config={config} onPointerDown={onPointerDown}>
            <PieChart {...PICTURE} aria-label={name} margin={SLICES_MARGIN}>
                <ChartTooltip
                    isAnimationActive={false}
                    content={(props: TooltipContentProps) => (
                        <Tip
                            {...props}
                            nameKey="slice"
                            value={(item) => format.value(slices[pointOf(item).row].figure)}
                        />
                    )}
                />
                <Pie
                    data={slices.map((slice) => ({ ...slice, cursor: cursorOf(0, slice.row) }))}
                    onClick={open(0)}
                    dataKey="size"
                    nameKey="slice"
                    rootTabIndex={-1}
                    innerRadius={data.type === 'doughnut' ? '60%' : 0}
                    startAngle={90}
                    endAngle={-270}
                    outerRadius={({ reach }: ChartSlice) => `${reach * 100}%`}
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
                                {format.value(slices[slice.index ?? 0].figure)}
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
