import { formatNumber, translator, type Chart } from '@halogenhq/core';
import { formatBucket, isPartialBucket } from '@halogenhq/core/chart';
import type { ChartDataset, ScriptableLineSegmentContext, ScriptableScaleContext } from 'chart.js';
import { describe, expect, it } from 'vitest';
import { chartConfig, fittedLabel, tooltipContent, type Look } from '@/components/widgets/chart-drawing';
import type { ChartFormats } from '@/components/widgets/chart';
import { english } from '@/test/catalog';

// jsdom has no canvas, so these read the configuration that the widget hands Chart.js.

const weekly: Chart = {
    type: 'bar',
    labels: ['2026-11-23', '2026-11-30'],
    datasets: [{ label: 'Posts', data: [3, 5] }],
    interval: 'week',
    partial: true,
};

function formats(data: Chart): ChartFormats {
    const options = { interval: data.interval, locale: 'en-US', timeZone: 'UTC' };
    return {
        label: (label) => formatBucket(String(label), options),
        longLabel: (label) => formatBucket(String(label), { ...options, style: 'long' }),
        value: (value) => formatNumber(value, { locale: 'en-US', ...data.yAxis }) ?? '',
        number: (value) => formatNumber(value, { locale: 'en-US' }) ?? '',
    };
}

const text = { color: 'rgb(98, 101, 93)', font: { family: 'Inter', size: 12, weight: 400 } };
const look = (marks: string[], labels = [text, text]): Look => ({
    marks,
    grid: '#e5e5e2',
    card: '#ffffff',
    text,
    labels,
});

function config(data: Chart, { marks = ['#23261e'], groups = false, rtl = false, labels = [text, text] } = {}) {
    const partial = (row: number) => isPartialBucket(data, row);
    return chartConfig({ data, groups, rtl, format: formats(data), partial, look: look(marks, labels) });
}

// A scale's scriptable option, read for the tick of the label at `index`.
function forTick<T>(option: unknown, index: number): T {
    return (option as (context: ScriptableScaleContext) => T)({ tick: { value: index } } as ScriptableScaleContext);
}

describe('chartConfig', () => {
    it('draws its first bucket at the inline start and its values beside it, on a right-to-left page', () => {
        const scales = config(weekly, { rtl: true }).options!.scales!;
        expect(scales.x).toMatchObject({ type: 'category', reverse: true, position: 'bottom' });
        expect(scales.y).toMatchObject({ type: 'linear', reverse: false, position: 'right' });
        const sideways = config({ ...weekly, horizontal: true }, { rtl: true });
        expect(sideways.options!.indexAxis).toBe('y');
        expect(sideways.options!.scales!.x).toMatchObject({ type: 'linear', reverse: true });
        expect(sideways.options!.scales!.y).toMatchObject({ type: 'category', position: 'right' });
    });

    it('dashes the line to the bucket still in progress, over no fill', () => {
        const [area] = config({ ...weekly, type: 'area' }).data.datasets as ChartDataset<'line'>[];
        const to = (p1DataIndex: number) => ({ p1DataIndex }) as ScriptableLineSegmentContext;
        const { borderDash, backgroundColor } = area.segment as {
            borderDash: (context: ScriptableLineSegmentContext) => unknown;
            backgroundColor: (context: ScriptableLineSegmentContext) => unknown;
        };
        expect([borderDash(to(0)), backgroundColor(to(0))]).toEqual([undefined, undefined]);
        expect([borderDash(to(1)), backgroundColor(to(1))]).toEqual([[4, 4], 'transparent']);
        const [line] = config({ ...weekly, type: 'line' }).data.datasets as ChartDataset<'line'>[];
        expect(line.segment).not.toHaveProperty('backgroundColor');
    });

    it("cuts a horizontal bar's label at the room that its axis has", () => {
        const ctx = { save() {}, restore() {}, measureText: (text: string) => ({ width: text.length * 7 }) };
        const axis = { maxWidth: 24 + 10 * 7, ctx: ctx as unknown as CanvasRenderingContext2D };
        expect(fittedLabel.call(axis, 'Desk mat', {})).toBe('Desk mat');
        expect(fittedLabel.call(axis, 'Aria Wireless Headphones', {})).toBe('Aria Wire…');
    });

    it('writes its axis labels short and its values in its number format', () => {
        const scales = config({ ...weekly, yAxis: { currency: 'USD' } }).options!.scales! as Record<
            string,
            { ticks: { callback: (value: number) => string } }
        >;
        expect(scales.x.ticks.callback(0)).toBe('Nov 23');
        expect(scales.y.ticks.callback(1200)).toBe('$1,200.00');
    });

    it("writes each label in its element's colour, which a stylesheet that hides it turns transparent", () => {
        const hidden = { ...text, color: 'transparent' };
        const ticks = (config(weekly, { labels: [text, hidden] }).options!.scales!.x as { ticks: object }).ticks as {
            color: unknown;
            font: unknown;
        };
        expect([forTick(ticks.color, 0), forTick(ticks.color, 1)]).toEqual([text.color, 'transparent']);
        expect(forTick(ticks.font, 0)).toEqual(text.font);
    });

    it('draws the bucket still in progress paler, and a hollow dot on a line at it alone', () => {
        const [bar] = config(weekly).data.datasets;
        expect(bar.backgroundColor).toEqual(['rgb(35, 38, 30)', 'rgba(35, 38, 30, 0.45)']);
        const [line] = config({ ...weekly, type: 'line' }).data.datasets;
        expect(line).toMatchObject({
            pointRadius: [0, 4],
            pointBackgroundColor: '#ffffff',
            pointBorderColor: '#23261e',
        });
    });

    it("colours each group of one series by a column, as a pie its slices, and a trend's bars alike", () => {
        const sections: Chart = {
            type: 'bar',
            labels: ['News', 'Guides'],
            datasets: [{ label: 'Posts', data: [3, 5] }],
        };
        const [grouped] = config(sections, { marks: ['#23261e', '#1d9999'], groups: true }).data.datasets;
        expect(grouped.backgroundColor).toEqual(['rgb(35, 38, 30)', 'rgb(29, 153, 153)']);
        const [trend] = config({ ...sections, partial: false }).data.datasets;
        expect(trend.backgroundColor).toEqual(['rgb(35, 38, 30)', 'rgb(35, 38, 30)']);
    });

    it("rounds only a stack's two ends, so the joins between its series stay square", () => {
        const sections = [
            { label: 'News', data: [1, 2] },
            { label: 'Guides', data: [2, 1] },
        ];
        const stacked = config({ ...weekly, datasets: sections, stacked: true }, { marks: ['#23261e', '#1d9999'] });
        for (const dataset of stacked.data.datasets)
            expect(dataset).toMatchObject({ borderRadius: 4, borderSkipped: 'middle' });
        expect(stacked.options!.scales!.y).toMatchObject({ stacked: true });
        expect(config({ ...weekly, stacked: true }).options!.scales!.y).toMatchObject({ stacked: false });
    });

    it('fills an area under its line, and a stacked one down to the series below', () => {
        const area: Chart = { ...weekly, type: 'area', partial: false };
        expect(config(area).data.datasets[0]).toMatchObject({
            fill: 'origin',
            backgroundColor: 'rgba(35, 38, 30, 0.2)',
        });
        const twice = { ...area, stacked: true, datasets: [...area.datasets, { label: 'Pages', data: [1, 1] }] };
        expect(config(twice, { marks: ['#23261e', '#1d9999'] }).data.datasets[1]).toMatchObject({ fill: 'stack' });
    });

    it('draws a pie and a doughnut out to 80% of their radius, and a polar area to its largest slice alike', () => {
        const pie: Chart = {
            type: 'pie',
            labels: ['Sponsors', 'Readers'],
            datasets: [{ label: 'Revenue', data: [8, 2] }],
        };
        expect(config(pie).options).toMatchObject({ radius: '80%', cutout: 0 });
        expect(config({ ...pie, type: 'doughnut' }).options).toMatchObject({ radius: '80%', cutout: '68.75%' });
        expect(config({ ...pie, type: 'polarArea' }).options!.scales!.r).toMatchObject({ display: false, max: 10 });
    });

    it('sizes a bubble by its area, from the smallest mark to the largest', () => {
        const bubble: Chart = {
            type: 'bubble',
            labels: [],
            datasets: [
                {
                    label: 'Talks',
                    points: [
                        { x: 1, y: 2, r: 0 },
                        { x: 3, y: 4, r: 10 },
                    ],
                },
            ],
        };
        const [points] = config(bubble).data.datasets;
        expect((points.data as { r: number }[]).map(({ r }) => r ** 2 * Math.PI)).toEqual([
            expect.closeTo(40),
            expect.closeTo(640),
        ]);
    });
});

describe('tooltipContent', () => {
    const t = translator({ panel: { locale: 'en', catalogUrl: english } as never });

    it("shows a polar area's slice with the slice's value, in the chart's number format", () => {
        const polar: Chart = {
            type: 'polarArea',
            labels: ['Sponsors', 'Readers'],
            datasets: [{ label: 'Revenue', data: [1200, 3] }],
            yAxis: { currency: 'USD' },
        };
        const marks = ['var(--chart-1)', 'var(--chart-2)'];
        expect(
            tooltipContent(polar, [{ datasetIndex: 0, dataIndex: 0 }], {
                groups: false,
                marks,
                format: formats(polar),
                partial: () => false,
                t,
            }),
        ).toEqual({
            rows: [{ color: 'var(--chart-1)', name: 'Sponsors', value: '$1,200.00' }],
        });
    });

    it("titles a bucket's values in full, each in its series' colour, and says that the last is in progress", () => {
        const partial = (row: number) => row === 1;
        const two: Chart = { ...weekly, datasets: [...weekly.datasets, { label: 'Pages', data: [1, 2] }] };
        const marks = ['var(--chart-1)', 'var(--chart-2)'];
        const points = [
            { datasetIndex: 0, dataIndex: 1 },
            { datasetIndex: 1, dataIndex: 1 },
        ];
        expect(tooltipContent(two, points, { groups: false, marks, format: formats(two), partial, t })).toEqual({
            title: 'Nov 30, 2026 (so far)',
            rows: [
                { color: 'var(--chart-1)', name: 'Posts', value: '5' },
                { color: 'var(--chart-2)', name: 'Pages', value: '2' },
            ],
        });
    });

    it("names a point's coordinates under its dataset", () => {
        const bubble: Chart = {
            type: 'bubble',
            labels: [],
            datasets: [{ label: 'Talks', points: [{ x: 30, y: 2, r: 40 }] }],
        };
        const content = tooltipContent(bubble, [{ datasetIndex: 0, dataIndex: 0 }], {
            groups: false,
            marks: ['var(--chart-1)'],
            format: formats(bubble),
            partial: () => false,
            t,
        });
        expect(content.title).toBe('Talks');
        expect(content.rows.map(({ name, value }) => [name, value])).toEqual([
            ['X', '30'],
            ['Y', '2'],
            ['Size', '40'],
        ]);
    });
});
