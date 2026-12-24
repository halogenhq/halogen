// @vitest-environment jsdom
import { CHART_LABELS_HOOK, formatNumber, type Chart } from '@halogenhq/core';
import { formatBucket, isPartialBucket } from '@halogenhq/core/chart';
import { usePage } from '@inertiajs/react';
import { cleanup, fireEvent, render, screen } from '@testing-library/react';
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
const attributes = (elements: Element[], name: string) => elements.map((element) => element.getAttribute(name));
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

    it('draws the bucket still in progress paler', () => {
        const bars = marks(draw(weekly), '.recharts-bar-rectangle path');
        expect(attributes(bars, 'fill-opacity')).toEqual([null, null, '0.45']);
    });

    it('dashes the line to the bucket still in progress, to a hollow dot at it alone', () => {
        const container = draw({ ...weekly, type: 'line' });
        expect(attributes(marks(container, '.recharts-line-curve'), 'stroke-dasharray')).toEqual([null, '4 4']);
        expect(attributes(marks(container, 'circle'), 'fill')).toEqual(['var(--card)']);
        cleanup();
        expect(marks(draw({ ...weekly, type: 'line', partial: false }), '.recharts-line-curve')).toHaveLength(1);
    });

    it('leaves the part of an area that is still in progress without a fill', () => {
        const areas = marks(draw({ ...weekly, type: 'area' }), '.recharts-area-area');
        expect(attributes(areas, 'fill-opacity')).toEqual(['0.4', '0']);
    });

    it("colours each group of one series by a column, as a pie its slices, and a trend's bars alike", () => {
        const sections: Chart = {
            type: 'bar',
            labels: ['News', 'Guides'],
            datasets: [{ label: 'Posts', data: [3, 5] }],
        };
        const fills = (container: Element, selector: string) => attributes(marks(container, selector), 'fill');
        expect(fills(draw(sections, { groups: true }), '.recharts-bar-rectangle path')).toEqual(['red', 'green']);
        cleanup();
        expect(fills(draw(sections), '.recharts-bar-rectangle path')).toEqual(['red', 'red']);
        cleanup();
        expect(fills(draw({ ...sections, type: 'pie' }), '.recharts-pie-sector path')).toEqual(['red', 'green']);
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

    it('steps through its categories by the keyboard, with each value once in its format', () => {
        const container = draw({ ...weekly, type: 'line', datasets: two, yAxis: { currency: 'USD' } });
        const chart = screen.getByRole('application', { name: 'Posts' });
        const tooltip = () => container.querySelector('.recharts-tooltip-wrapper')?.textContent;
        fireEvent.focus(chart);
        expect(tooltip()).toBe('Nov 16, 2026News$1.00Guides$2.00');
        fireEvent.keyDown(chart, { key: 'ArrowRight' });
        expect(tooltip()).toBe('Nov 23, 2026News$2.00Guides$1.00');
        fireEvent.keyDown(chart, { key: 'ArrowRight' });
        expect(tooltip()).toBe('Nov 30, 2026 (so far)News$4.00Guides$3.00');
    });

    it('is a picture named after the chart where it has no categories to step through', () => {
        const points = [{ x: 1, y: 2, r: 3 }];
        const kinds: Chart[] = [
            { type: 'polarArea', labels: ['News'], datasets: [{ label: 'Posts', data: [3] }] },
            { type: 'bubble', labels: [], datasets: [{ label: 'Posts', points }] },
            { type: 'scatter', labels: [], datasets: [{ label: 'Posts', points }] },
        ];
        for (const data of kinds) {
            draw(data);
            expect(screen.getByRole('img', { name: 'Posts' }).getAttribute('tabindex')).toBeNull();
            cleanup();
        }
    });

    it('labels the spokes of a radar', () => {
        const container = draw({ type: 'radar', labels: ['News', 'Guides', 'Opinion'], datasets: two });
        expect(labels(container).map(([text]) => text)).toEqual(['News', 'Guides', 'Opinion']);
    });
});
