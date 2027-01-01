// @vitest-environment jsdom
import { CHART_LABELS_HOOK, formatNumber, type Chart } from '@halogenhq/core';
import { formatBucket, isPartialBucket } from '@halogenhq/core/chart';
import { router, usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render } from '@testing-library/react';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { ChartDrawing } from '@/components/widgets/chart-drawing';
import { catalogOf, english } from '@/test/catalog';

const rightToLeft = catalogOf({ 'layout.direction': 'rtl' });

afterEach(cleanup);

const weekly: Chart = {
    type: 'bar',
    labels: ['2026-11-16', '2026-11-23', '2026-11-30'],
    datasets: [{ label: 'Posts', data: [2, 3, 5] }],
    interval: 'week',
    partial: true,
};
const two = [
    { label: 'News', data: [1, 2, 4] },
    { label: 'Guides', data: [2, 1, 3] },
];

function draw(data: Chart, { groups = false, catalogUrl = english } = {}) {
    vi.mocked(usePage).mockReturnValue({
        props: { panel: { locale: 'en', catalogUrl }, auth: { user: null } },
    } as unknown as ReturnType<typeof usePage>);
    const options = { interval: data.interval, locale: 'en-US', timeZone: 'UTC' };
    const { container } = render(
        <ChartDrawing
            data={data}
            name="Posts"
            groups={groups}
            marks={['red', 'green', 'blue']}
            partial={(row) => isPartialBucket(data, row)}
            format={{
                label: (label) => formatBucket(String(label), options),
                longLabel: (label) => formatBucket(String(label), { ...options, style: 'long' }),
                value: (value) => formatNumber(value, { locale: 'en-US', ...data.yAxis }) ?? '',
                number: (value) => formatNumber(value, { locale: 'en-US' }) ?? '',
            }}
        />,
    );
    return container;
}

const marks = (container: Element, selector: string) => [...container.querySelectorAll(selector)];
const labels = (container: Element) =>
    marks(container, `[${CHART_LABELS_HOOK}]`).map((label) => [label.textContent, Number(label.getAttribute('x'))]);

describe('ChartDrawing', () => {
    it('writes its category labels short and its values in its number format', () => {
        const container = draw({ ...weekly, yAxis: { currency: 'USD' } });
        expect(labels(container).map(([text]) => text)).toEqual(['Nov 16', 'Nov 23', 'Nov 30']);
        expect(container.textContent).toContain('$3.00');
    });

    it('draws its first bucket at the inline start, on a right-to-left page too', () => {
        const [[, first], [, second]] = labels(draw(weekly)) as [string, number][];
        expect(first).toBeLessThan(second);
        cleanup();
        const [[, last], [, before]] = labels(draw(weekly, { catalogUrl: rightToLeft })) as [string, number][];
        expect(last).toBeGreaterThan(before);
    });

    it('names every bar of a horizontal chart whose rows hold a line of text each', () => {
        const names = Array.from({ length: 10 }, (_, index) => `Product ${index}`);
        const rectOf = Element.prototype.getBoundingClientRect;
        vi.spyOn(Element.prototype, 'getBoundingClientRect').mockImplementation(function (this: Element) {
            return this.id === 'recharts_measurement_span' ? new DOMRect(0, 0, 20, 20) : rectOf.call(this);
        });
        const chart = draw({
            type: 'bar',
            horizontal: true,
            labels: names,
            datasets: [{ label: 'Units', data: names.map((_, index) => index + 1) }],
        });
        expect(labels(chart).map(([text]) => text)).toEqual(names);
        vi.restoreAllMocks();
    });

    it('leaves a pie, whose values its table lists, out of the tab order', () => {
        const chart = draw({ type: 'pie', labels: ['Zebra', 'Ant'], datasets: [{ label: 'Posts', data: [3, 5] }] });
        expect(chart.querySelectorAll('[tabindex="0"]')).toHaveLength(0);
    });

    it("writes a slice's value beside it, unless the slice is too thin for it", () => {
        const values = marks(
            draw({
                type: 'pie',
                labels: ['News', 'Tips', 'Guides'],
                datasets: [{ label: 'Posts', data: [60, 1, 39] }],
            }),
            'text',
        );
        expect(values.map((value) => value.textContent)).toEqual(['60', '39']);
    });

    it('keeps the value of a slice at the top within the chart, a line of text from its edge', () => {
        for (const type of ['pie', 'doughnut', 'polarArea'] as const) {
            cleanup();
            const chart = draw({
                type,
                labels: ['News', 'Tips', 'Guides'],
                datasets: [{ label: 'Posts', data: [5, 90, 5] }],
            });
            for (const value of marks(chart, 'text')) {
                expect(Number(value.getAttribute('y')), type).toBeGreaterThanOrEqual(8);
            }
        }
    });

    it('opens the records behind a bar or a slice, and shows a pointer over one that has them', () => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        const open = (data: Chart, selector: string) =>
            marks(draw(data), selector).map((mark) => {
                visit.mockClear();
                fireEvent.pointerDown(mark);
                fireEvent.click(mark);
                expect(mark.querySelector('path')?.getAttribute('cursor')).toBe(visit.mock.lastCall ? 'pointer' : null);
                return visit.mock.lastCall?.[0];
            });
        const urls = ['/posts?week=1', null, '/posts?week=3'];
        const bars = { ...weekly, datasets: [{ ...weekly.datasets[0], urls }] };
        expect(open(bars, '.recharts-bar-rectangle')).toEqual([urls[0], undefined, urls[2]]);
        cleanup();
        const pie: Chart = {
            type: 'pie',
            labels: ['Zebra', 'Ant'],
            datasets: [{ label: 'Posts', data: [3, 5], urls }],
        };
        expect(open(pie, '.recharts-pie-sector')).toEqual([urls[0], undefined]);
        visit.mockRestore();
    });

    it('labels the spokes of a radar', () => {
        const container = draw({ type: 'radar', labels: ['News', 'Guides', 'Opinion'], datasets: two });
        expect(labels(container).map(([text]) => text)).toEqual(['News', 'Guides', 'Opinion']);
    });
});
