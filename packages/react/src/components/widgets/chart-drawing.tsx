import { CHART_LABELS_HOOK, type Chart as ChartData, type Translator } from '@halogenhq/core';
import {
    ArcElement,
    BarController,
    BarElement,
    BubbleController,
    CategoryScale,
    Chart,
    DoughnutController,
    Filler,
    LinearScale,
    LineController,
    LineElement,
    PieController,
    PointElement,
    PolarAreaController,
    RadarController,
    RadialLinearScale,
    ScatterController,
    Tooltip,
    type ChartConfiguration,
    type ChartDataset,
    type ChartOptions,
    type ChartType,
    type FontSpec,
    type Scale,
    type ScriptableScaleContext,
    type ScriptableScalePointLabelContext,
    type TooltipModel,
    type TooltipPositionerFunction,
} from 'chart.js';
import { color, toFont } from 'chart.js/helpers';
import { useEffect, useLayoutEffect, useRef, useState, type RefObject } from 'react';
import type { ChartFormats } from '@/components/widgets/chart';
import { useDirection, useTranslator } from '@/lib/i18n';

Chart.register(
    ArcElement,
    BarController,
    BarElement,
    BubbleController,
    CategoryScale,
    DoughnutController,
    Filler,
    LinearScale,
    LineController,
    LineElement,
    PieController,
    PointElement,
    PolarAreaController,
    RadarController,
    RadialLinearScale,
    ScatterController,
    Tooltip,
);

declare module 'chart.js' {
    interface TooltipPositionerMap {
        cursor: TooltipPositionerFunction<ChartType>;
    }
}

// The tooltip follows the pointer, as the design's does.
Tooltip.positioners.cursor = (_items, position) => position;

type Text = { color: string; font: Partial<FontSpec> };

// What the drawing reads from the page's styles: the marks' colours from core's tokens, the grid's and the card's, the
// text's colour and font, and each category label's from its element, which a theme or a screenshot's stylesheet styles
// through `CHART_LABELS_HOOK`.
export type Look = { marks: string[]; grid: string; card: string; text: Text; labels: Text[] };

function readLook(canvas: HTMLCanvasElement, marks: string[]): Look {
    const style = getComputedStyle(canvas);
    const token = (css: string) => {
        const name = /^var\((--[\w-]+)\)$/.exec(css)?.[1];
        return name ? style.getPropertyValue(name).trim() : css;
    };
    return {
        marks: marks.map(token),
        grid: token('var(--border)'),
        card: token('var(--card)'),
        text: textOf(style),
        labels: [...canvas.querySelectorAll(`[${CHART_LABELS_HOOK}]`)].map((label) => textOf(getComputedStyle(label))),
    };
}

function textOf(style: CSSStyleDeclaration): Text {
    return {
        color: style.visibility === 'hidden' ? 'transparent' : style.color,
        font: { family: style.fontFamily, size: Number.parseFloat(style.fontSize), weight: Number(style.fontWeight) },
    };
}

// What changes the look: the colour scheme's class on the root, a stylesheet that comes or goes, and a font that
// finishes loading.
function watchLook(changed: () => void): () => void {
    const observer = new MutationObserver(changed);
    observer.observe(document.documentElement, { attributes: true });
    observer.observe(document.head, { childList: true });
    document.fonts.addEventListener('loadingdone', changed);
    return () => {
        observer.disconnect();
        document.fonts.removeEventListener('loadingdone', changed);
    };
}

function alpha(value: string, opacity: number): string {
    const parsed = color(value);
    return parsed.valid ? (parsed.alpha(opacity).rgbString() ?? value) : value;
}

type Point = { datasetIndex: number; dataIndex: number };

type ConfigOptions = {
    data: ChartData;
    groups: boolean;
    rtl: boolean;
    format: ChartFormats;
    partial: (row: number) => boolean;
    look: Look;
    onTooltip?: (tooltip: TooltipModel<ChartType>) => void;
};

// Chart.js's configuration of the chart, in the panel's look. The schema's chart is Chart.js's model, so its labels and
// datasets go over as they are.
export function chartConfig(options: ConfigOptions): ChartConfiguration {
    const { data, onTooltip } = options;
    const base: ChartOptions = {
        responsive: true,
        maintainAspectRatio: false,
        animation: false,
        plugins: {
            tooltip: { enabled: false, position: 'cursor', external: ({ tooltip }) => onTooltip?.(tooltip) },
        },
    };
    switch (data.type) {
        case 'pie':
        case 'doughnut':
        case 'polarArea':
            return sliced(options, base);
        case 'scatter':
        case 'bubble':
            return points(options, base);
        case 'radar':
            return radar(options, base);
        default:
            return cartesian(options, base);
    }
}

// A label's text, which its element styles, or the axis's.
function labelText(look: Look, index: number): Text {
    return look.labels[index] ?? look.text;
}

// The radar's rings and spokes in the grid's colour, without the values along them.
function radar({ data, format, look }: ConfigOptions, base: ChartOptions): ChartConfiguration {
    return {
        type: 'radar',
        data: {
            labels: data.labels,
            datasets: data.datasets.map((dataset, index) => ({
                label: dataset.label,
                data: dataset.data ?? [],
                borderColor: look.marks[index],
                backgroundColor: alpha(look.marks[index], 0.2),
                borderWidth: 1,
                fill: true,
                pointRadius: 0,
                pointHoverRadius: 0,
            })),
        },
        options: {
            ...base,
            interaction: { mode: 'index', intersect: false },
            layout: { padding: 5 },
            scales: {
                r: {
                    beginAtZero: true,
                    grid: { color: look.grid },
                    angleLines: { color: look.grid },
                    ticks: { display: false },
                    pointLabels: {
                        callback: (_label, index) => format.label(data.labels[index]),
                        color: ({ index }: ScriptableScalePointLabelContext) => labelText(look, index).color,
                        font: ({ index }: ScriptableScalePointLabelContext) => labelText(look, index).font,
                    },
                },
            },
        },
    };
}

const curves = { linear: { tension: 0 }, smooth: { cubicInterpolationMode: 'monotone' }, step: { stepped: 'middle' } };

// Chart.js's default length of a tick's mark, whose room the axis keeps.
const TICK_LENGTH = 8;
const TICK_PADDING = 8;

// The axis of horizontal bars takes up to half the chart, which would cut the start of a longer label. The tooltip and
// the table have it whole.
export function fittedLabel(this: Pick<Scale, 'ctx' | 'maxWidth'>, label: string, font: Partial<FontSpec>): string {
    const { ctx } = this;
    ctx.save();
    ctx.font = toFont(font).string;
    const room = this.maxWidth - TICK_LENGTH - 2 * TICK_PADDING;
    let text = label;
    for (let end = label.length - 1; end > 0 && ctx.measureText(text).width > room; end--) {
        text = `${label.slice(0, end).trimEnd()}…`;
    }
    ctx.restore();
    return text;
}

// Lines, areas and bars over the chart's labels. The value axis sits at the inline start, so a right-to-left page draws
// its first label on the right. The bucket still in progress has a figure that isn't final: its bar is paler, and the
// line that leads to it dashed, to a hollow dot, over no fill.
function cartesian(
    { data, groups, rtl, format, partial, look }: ConfigOptions,
    base: ChartOptions,
): ChartConfiguration {
    const horizontal = data.type === 'bar' && Boolean(data.horizontal);
    const stacked = Boolean(data.stacked) && data.datasets.length > 1;
    const datasets = data.datasets.map((dataset, index): ChartDataset => {
        const mark = look.marks[index];
        if (data.type === 'bar') {
            const fills = data.labels.map((_, row) => alpha(groups ? look.marks[row] : mark, partial(row) ? 0.45 : 1));
            return {
                type: 'bar',
                label: dataset.label,
                data: dataset.data ?? [],
                backgroundColor: fills,
                hoverBackgroundColor: fills,
                borderRadius: 4,
                // In a stack only its two ends are rounded, so that the joins between the series stay square.
                borderSkipped: 'middle',
            };
        }
        const area = data.type === 'area';
        return {
            type: 'line',
            label: dataset.label,
            data: dataset.data ?? [],
            borderColor: mark,
            backgroundColor: area ? alpha(mark, 0.2) : mark,
            borderWidth: area ? 1 : 2,
            fill: area ? (stacked ? 'stack' : 'origin') : false,
            pointRadius: data.labels.map((_, row) => (partial(row) ? 4 : 0)),
            pointBackgroundColor: look.card,
            pointBorderColor: mark,
            pointBorderWidth: 2,
            pointHoverRadius: 4,
            pointHoverBackgroundColor: mark,
            pointHoverBorderWidth: 0,
            segment: {
                borderDash: ({ p1DataIndex }) => (partial(p1DataIndex) ? [4, 4] : undefined),
                ...(area && {
                    backgroundColor: ({ p1DataIndex }) => (partial(p1DataIndex) ? 'transparent' : undefined),
                }),
            },
            ...curves[data.curve ?? 'linear'],
        } as ChartDataset;
    });
    const category = {
        type: 'category' as const,
        reverse: rtl && !horizontal,
        position: horizontal ? (rtl ? ('right' as const) : ('left' as const)) : ('bottom' as const),
        stacked,
        grid: { display: false },
        border: { display: false },
        ticks: {
            // Labels under each other need less room between them than labels in a row.
            autoSkipPadding: horizontal ? 2 : 24,
            maxRotation: 0,
            padding: TICK_PADDING,
            callback(this: Scale, value: number | string) {
                const label = format.label(data.labels[Number(value)]);
                return horizontal ? fittedLabel.call(this, label, labelText(look, Number(value)).font) : label;
            },
            color: ({ tick }: ScriptableScaleContext) => labelText(look, tick.value).color,
            font: ({ tick }: ScriptableScaleContext) => labelText(look, tick.value).font,
        },
    };
    const values = {
        type: 'linear' as const,
        beginAtZero: true,
        reverse: rtl && horizontal,
        position: horizontal ? ('bottom' as const) : rtl ? ('right' as const) : ('left' as const),
        stacked,
        grid: { color: alpha(look.grid, 0.5), drawTicks: false },
        border: { display: false },
        ticks: {
            precision: 0,
            maxTicksLimit: 5,
            padding: 8,
            color: look.text.color,
            font: look.text.font,
            callback: (value: number | string) => format.value(value),
        },
    };
    return {
        type: data.type === 'bar' ? 'bar' : 'line',
        data: { labels: data.labels, datasets },
        options: {
            ...base,
            indexAxis: horizontal ? 'y' : 'x',
            interaction: { mode: 'index', intersect: false, axis: horizontal ? 'y' : 'x' },
            layout: { padding: { top: 5, bottom: 5, left: rtl ? 8 : 0, right: rtl ? 0 : 8 } },
            scales: horizontal ? { x: values, y: category } : { x: category, y: values },
        },
    };
}

// A pie, a doughnut and a polar area draw their first dataset, a slice for each label, out to 80% of their radius. A
// polar area's slices are as wide as each other and as long as their value.
function sliced({ data, look }: ConfigOptions, base: ChartOptions): ChartConfiguration {
    const dataset = data.datasets[0];
    const values = dataset?.data ?? [];
    const largest = Math.max(...values, 0);
    return {
        type: data.type === 'polarArea' ? 'polarArea' : data.type === 'doughnut' ? 'doughnut' : 'pie',
        data: {
            labels: data.labels,
            datasets: [
                {
                    label: dataset?.label,
                    data: values,
                    backgroundColor: look.marks,
                    hoverBackgroundColor: look.marks,
                    borderWidth: 0,
                },
            ],
        },
        options: {
            ...base,
            interaction: { mode: 'nearest', intersect: true },
            layout: { padding: 5 },
            ...(data.type === 'polarArea'
                ? { scales: { r: { display: false, beginAtZero: true, max: largest ? largest / 0.8 : undefined } } }
                : // The doughnut's hole is 55% of the largest radius.
                  { radius: '80%', cutout: data.type === 'doughnut' ? '68.75%' : 0 }),
        } as ChartOptions,
    };
}

// A scatter's and a bubble's points, a bubble's as large as its size: their areas run from 40 to 640 square pixels, from
// no size to the largest. The room above the highest tick shows a point on it whole, more for a bubble.
function points({ data, rtl, format, look }: ConfigOptions, base: ChartOptions): ChartConfiguration {
    const bubble = data.type === 'bubble';
    const largest = Math.max(
        ...data.datasets.flatMap((dataset) => (dataset.points ?? []).map((point) => point.r ?? 0)),
        0,
    );
    const radius = (size: number) => Math.sqrt((40 + (largest ? size / largest : 0) * 600) / Math.PI);
    const grid = { color: alpha(look.grid, 0.5), drawTicks: false };
    const ticks = { maxTicksLimit: 5, padding: 8, color: look.text.color, font: look.text.font };
    return {
        type: bubble ? 'bubble' : 'scatter',
        data: {
            datasets: data.datasets.map((dataset, index) => ({
                label: dataset.label,
                data: (dataset.points ?? []).map((point) =>
                    bubble ? { x: point.x, y: point.y, r: radius(point.r ?? 0) } : { x: point.x, y: point.y },
                ),
                backgroundColor: look.marks[index],
                hoverBackgroundColor: look.marks[index],
                borderWidth: 0,
                hoverRadius: 0,
                pointRadius: 4.5,
                pointHoverRadius: 4.5,
                clip: false,
            })),
        },
        options: {
            ...base,
            interaction: { mode: 'nearest', intersect: true },
            layout: { padding: { top: bubble ? 16 : 8, bottom: 5, left: rtl ? 8 : 0, right: rtl ? 0 : 8 } },
            scales: {
                x: {
                    type: 'linear',
                    beginAtZero: true,
                    reverse: rtl,
                    grid,
                    border: { display: false },
                    ticks: { ...ticks, callback: (value) => format.number(value) },
                },
                y: {
                    type: 'linear',
                    beginAtZero: true,
                    position: rtl ? 'right' : 'left',
                    grid,
                    border: { display: false },
                    ticks: { ...ticks, callback: (value) => format.value(value) },
                },
            },
        },
    } as ChartConfiguration;
}

type Row = { color: string; name: string; value: string };

// What the tooltip shows of the points under the pointer, in the chart's formats: a slice's label and value, a point's
// coordinates under its dataset, or a label's values in each series.
export function tooltipContent(
    data: ChartData,
    points: Point[],
    {
        groups,
        marks,
        format,
        partial,
        t,
    }: { groups: boolean; marks: string[]; format: ChartFormats; partial: (row: number) => boolean; t: Translator },
): { title?: string; rows: Row[] } {
    const [first] = points;
    if (!first) return { rows: [] };
    if (data.type === 'pie' || data.type === 'doughnut' || data.type === 'polarArea') {
        return {
            rows: points.map(({ datasetIndex, dataIndex }) => ({
                color: marks[dataIndex],
                name: format.longLabel(data.labels[dataIndex]),
                value: format.value(data.datasets[datasetIndex]?.data?.[dataIndex]),
            })),
        };
    }
    if (data.type === 'scatter' || data.type === 'bubble') {
        const dataset = data.datasets[first.datasetIndex];
        const point = dataset?.points?.[first.dataIndex];
        const color = marks[first.datasetIndex];
        return {
            title: dataset?.label,
            rows: [
                { color, name: t('widgets.chart.x'), value: format.number(point?.x) },
                { color, name: t('widgets.chart.y'), value: format.value(point?.y) },
                ...(data.type === 'bubble'
                    ? [{ color, name: t('widgets.chart.size'), value: format.number(point?.r) }]
                    : []),
            ],
        };
    }
    const label = format.longLabel(data.labels[first.dataIndex]);
    return {
        title: partial(first.dataIndex) ? t('widgets.chart.partial', { label }) : label,
        rows: points.map(({ datasetIndex, dataIndex }) => ({
            color: groups ? marks[dataIndex] : marks[datasetIndex],
            name: data.datasets[datasetIndex]?.label ?? '',
            value: format.value(data.datasets[datasetIndex]?.data?.[dataIndex]),
        })),
    };
}

type Tip = { x: number; y: number; points: Point[] };

type Props = {
    canvas: RefObject<HTMLCanvasElement | null>;
    data: ChartData;
    groups: boolean;
    // The CSS colours of the marks, which the canvas resolves and the tooltip shows as they are.
    marks: string[];
    format: ChartFormats;
    // The widget says which bucket is still in progress, so that Chart.js's chunk shares no module with the chart's.
    partial: (row: number) => boolean;
};

// Draws the chart on its widget's canvas, again when the look changes, and shows the tooltip beside the pointer.
export function ChartDrawing({ canvas, data, groups, marks, format, partial }: Props) {
    const t = useTranslator();
    const rtl = useDirection() === 'rtl';
    const [tip, setTip] = useState<Tip | null>(null);
    useEffect(() => {
        const element = canvas.current;
        // A browser that gives no 2D context, as jsdom, draws nothing, and the table still holds the values.
        if (!element?.getContext('2d')) return;
        let chart: Chart | undefined;
        let drawn = '';
        const draw = () => {
            const look = readLook(element, marks);
            const key = JSON.stringify(look);
            if (key === drawn) return;
            drawn = key;
            chart?.destroy();
            setTip(null);
            const onTooltip = (tooltip: TooltipModel<ChartType>) =>
                setTip(
                    tooltip.opacity === 0
                        ? null
                        : {
                              x: tooltip.caretX,
                              y: tooltip.caretY,
                              points: tooltip.dataPoints.map(({ datasetIndex, dataIndex }) => ({
                                  datasetIndex,
                                  dataIndex,
                              })),
                          },
                );
            chart = new Chart(element, chartConfig({ data, groups, rtl, format, partial, look, onTooltip }));
        };
        draw();
        const stop = watchLook(draw);
        return () => {
            stop();
            chart?.destroy();
        };
    }, [canvas, data, groups, marks, rtl, format, partial]);
    if (!tip) return null;
    return <ChartTooltip tip={tip} {...tooltipContent(data, tip.points, { groups, marks, format, partial, t })} />;
}

// Away from the pointer by this much, and on its other side where the box has no room.
const OFFSET = 10;

function ChartTooltip({ tip, title, rows }: { tip: Tip; title?: string; rows: Row[] }) {
    const ref = useRef<HTMLDivElement>(null);
    useLayoutEffect(() => {
        const element = ref.current;
        const box = element?.offsetParent;
        if (!element || !box) return;
        const place = (at: number, size: number, room: number) =>
            at + OFFSET + size > room ? Math.max(at - OFFSET - size, 0) : at + OFFSET;
        element.style.left = `${place(tip.x, element.offsetWidth, box.clientWidth)}px`;
        element.style.top = `${place(tip.y, element.offsetHeight, box.clientHeight)}px`;
    });
    return (
        <div
            ref={ref}
            aria-hidden
            className="pointer-events-none absolute top-0 left-0 z-10 grid min-w-32 items-start gap-1.5 rounded-lg border border-border/50 bg-background px-2.5 py-1.5 text-xs shadow-xl"
        >
            {title && <div className="font-medium">{title}</div>}
            <div className="grid gap-1.5">
                {rows.map((row, index) => (
                    <div key={index} className="flex w-full flex-wrap items-center gap-2">
                        <div className="size-2.5 shrink-0 rounded-xs" style={{ backgroundColor: row.color }} />
                        <div className="flex flex-1 items-center justify-between gap-2 leading-none">
                            <span className="text-muted-foreground">{row.name}</span>
                            <span className="font-mono font-medium text-foreground tabular-nums">{row.value}</span>
                        </div>
                    </div>
                ))}
            </div>
        </div>
    );
}
