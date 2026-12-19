import { afterWrites, CHART_LABELS_HOOK, chartColor, formatNumber, trim, type Chart } from '@halogenhq/core';
import { formatBucket, isChartEmpty, isPartialBucket } from '@halogenhq/core/chart';
import { router } from '@inertiajs/react';
import { ChevronDownIcon } from 'lucide-react';
import { useCallback, useMemo, useRef, useState, type CSSProperties } from 'react';
import { disclosureToggle, fieldSurface } from '@/components/fields/control-state';
import { BrowserSuspense } from '@/components/suspense';
import { Button } from '@/components/ui/button';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { WidgetEmptyStateView } from '@/components/widgets/stats-overview';
import { cn } from '@/lib/cn';
import { useFormattingLocale, useTimeZone } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import { lazyExport } from '@/lib/lazy';
import { chunks } from '@/lib/page-chunks';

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

// The canvas is a picture named after the chart, so its table of values is the keyboard's and assistive technology's way
// to what it shows.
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
            <Figure data={data} heading={heading} colorsGroups={colorsGroups} />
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

// Chart.js draws in the browser alone, so the server's page holds the canvas, its legend and its table.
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

function box(data: Chart): CSSProperties {
    const height = data.type === 'bar' && data.horizontal ? 320 : isSliced(data) || data.type === 'radar' ? 288 : 256;
    return { blockSize: `${Math.min(data.maxHeight ?? height, height)}px` };
}

// The canvas holds the labels of its category axis as elements, hidden with it from assistive technology, which reads the
// values from the table.
// A theme or a screenshot's stylesheet styles them through `CHART_LABELS_HOOK`, and the drawing writes each in its
// element's colour, font and visibility.
function Figure({ data, heading, colorsGroups }: { data: Chart; heading?: string | null; colorsGroups: boolean }) {
    const t = useTranslator();
    const format = useFormats(data);
    const canvas = useRef<HTMLCanvasElement>(null);
    const { groups, marks } = useMemo(() => chartMarks(data, colorsGroups), [data, colorsGroups]);
    const partial = useCallback((row: number) => isPartialBucket(data, row), [data]);
    const axis = !isSliced(data) && data.type !== 'scatter' && data.type !== 'bubble';
    const name = heading || t('widgets.chart.unnamed');
    const legend = isSliced(data)
        ? data.labels.map((label, index) => ({ label: format.longLabel(label), color: marks[index] }))
        : data.datasets.length > 1
          ? data.datasets.map((dataset, index) => ({ label: dataset.label, color: marks[index] }))
          : [];
    return (
        <div className="relative flex flex-col text-xs" style={box(data)}>
            <div className="relative min-h-0 flex-1">
                <canvas ref={canvas} role="img" aria-hidden className="text-muted-foreground">
                    {axis &&
                        data.labels.map((label, index) => (
                            <span key={index} {...{ [CHART_LABELS_HOOK]: '' }}>
                                {format.label(label)}
                            </span>
                        ))}
                </canvas>
            </div>
            {legend.length > 0 && (
                // A legend wraps in a card narrower than its one row, rather than run past the card's edge.
                <ul
                    aria-label={t('widgets.chart.legend', { heading: name })}
                    className="flex flex-wrap items-center justify-center gap-x-4 gap-y-1 pt-3"
                >
                    {legend.map((item, index) => (
                        <li key={index} className="flex items-center gap-1.5">
                            <span className="size-2 shrink-0 rounded-xs" style={{ backgroundColor: item.color }} />
                            {item.label}
                        </li>
                    ))}
                </ul>
            )}
            <BrowserSuspense fallback={null}>
                <ChartDrawing
                    canvas={canvas}
                    data={data}
                    groups={groups}
                    marks={marks}
                    format={format}
                    partial={partial}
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
