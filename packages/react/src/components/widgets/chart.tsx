import { Area, AreaChart, Bar, BarChart, CartesianGrid, Line, LineChart, Pie, PieChart, XAxis, YAxis } from 'recharts';
import {
    ChartContainer,
    ChartLegend,
    ChartLegendContent,
    ChartTooltip,
    ChartTooltipContent,
    type ChartConfig,
} from '@/components/ui/chart';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { chartColor } from '@/components/widgets/chart-color';
import { formatNumber } from '@/lib/format';
import { useTranslator } from '@/lib/i18n';
import type { Chart } from '@/types';

/**
 * A chart widget's chart, drawn with Recharts through shadcn's chart, and its values as a table under a disclosure,
 * which is what assistive technology reads: the drawing itself is hidden from it. A chart without values says so.
 */
export function ChartWidget({ data, heading }: { data: Chart; heading?: string | null }) {
    const t = useTranslator();
    const empty = data.labels.length === 0 || data.datasets.every((dataset) => dataset.data.length === 0);
    if (empty) return <p className="py-8 text-center text-sm text-muted-foreground">{t('widgets.empty')}</p>;
    return (
        <div className="flex flex-col gap-3">
            <div aria-hidden>
                <Drawing data={data} />
            </div>
            <details className="text-sm">
                <summary className="cursor-pointer text-muted-foreground">{t('widgets.chart.data')}</summary>
                <DataTable data={data} caption={heading} />
            </details>
        </div>
    );
}

function Drawing({ data }: { data: Chart }) {
    if (data.type === 'pie' || data.type === 'doughnut') {
        const dataset = data.datasets[0];
        const config: ChartConfig = Object.fromEntries(
            data.labels.map((label, index) => [`s${index}`, { label, color: chartColor(null, index) }]),
        );
        const slices = data.labels.map((label, index) => ({
            key: `s${index}`,
            label,
            value: dataset?.data[index] ?? 0,
            fill: `var(--color-s${index})`,
        }));
        return (
            <ChartContainer config={config} className="mx-auto aspect-square max-h-72">
                <PieChart accessibilityLayer={false}>
                    <ChartTooltip content={<ChartTooltipContent nameKey="key" hideLabel />} />
                    <Pie
                        data={slices}
                        dataKey="value"
                        nameKey="key"
                        innerRadius={data.type === 'doughnut' ? '55%' : 0}
                        isAnimationActive={false}
                        // The drawing is hidden from assistive technology, so its slices take no tab stop.
                        rootTabIndex={-1}
                    />
                    <ChartLegend content={<ChartLegendContent nameKey="key" />} />
                </PieChart>
            </ChartContainer>
        );
    }
    const config: ChartConfig = Object.fromEntries(
        data.datasets.map((dataset, index) => [
            `d${index}`,
            { label: dataset.label, color: chartColor(dataset.color, index) },
        ]),
    );
    const rows = data.labels.map((label, row) =>
        Object.fromEntries([
            ['label', label],
            ...data.datasets.map((dataset, index) => [`d${index}`, dataset.data[row] ?? 0]),
        ]),
    );
    const series = data.datasets.map((_, index) => {
        const key = `d${index}`;
        const color = `var(--color-${key})`;
        switch (data.type) {
            case 'bar':
                return <Bar key={key} dataKey={key} fill={color} radius={4} isAnimationActive={false} />;
            case 'area':
                return (
                    <Area
                        key={key}
                        dataKey={key}
                        type="monotone"
                        stroke={color}
                        fill={color}
                        fillOpacity={0.2}
                        isAnimationActive={false}
                    />
                );
            default:
                return (
                    <Line
                        key={key}
                        dataKey={key}
                        type="monotone"
                        stroke={color}
                        strokeWidth={2}
                        dot={false}
                        isAnimationActive={false}
                    />
                );
        }
    });
    const Cartesian = data.type === 'bar' ? BarChart : data.type === 'area' ? AreaChart : LineChart;
    return (
        <ChartContainer config={config} className="aspect-auto h-64 w-full">
            <Cartesian data={rows} accessibilityLayer={false} margin={{ left: 0, right: 8 }}>
                <CartesianGrid vertical={false} />
                <XAxis dataKey="label" tickLine={false} axisLine={false} tickMargin={8} minTickGap={24} />
                <YAxis tickLine={false} axisLine={false} width={40} allowDecimals={false} />
                <ChartTooltip content={<ChartTooltipContent />} />
                {data.datasets.length > 1 && <ChartLegend content={<ChartLegendContent />} />}
                {series}
            </Cartesian>
        </ChartContainer>
    );
}

/** The chart's values: a row per label, and a column per dataset. A pie shows its first dataset alone. */
function DataTable({ data, caption }: { data: Chart; caption?: string | null }) {
    const t = useTranslator();
    const datasets = data.type === 'pie' || data.type === 'doughnut' ? data.datasets.slice(0, 1) : data.datasets;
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
                            {label}
                        </TableHead>
                        {datasets.map((dataset, index) => (
                            <TableCell key={index} className="text-end tabular-nums">
                                {formatNumber(dataset.data[row], {})}
                            </TableCell>
                        ))}
                    </TableRow>
                ))}
            </TableBody>
        </Table>
    );
}
