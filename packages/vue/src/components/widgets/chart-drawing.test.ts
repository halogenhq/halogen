// @vitest-environment jsdom
import { CHART_LABELS_HOOK, formatNumber, type Chart } from '@halogenhq/core';
import { formatBucket, isPartialBucket } from '@halogenhq/core/chart';
import { router } from '@inertiajs/vue3';
import { fireEvent, screen } from '@testing-library/vue';
import { VisGroupedBarSelectors } from '@unovis/vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import ChartDrawing from '@/components/widgets/chart/chart-drawing.vue';
import { catalogOf, english } from '@/test/catalog';
import { page } from '@/test/page';
import { render } from '@/test/render';

const { panel } = page.props;
const rightToLeft = catalogOf({ 'layout.direction': 'rtl' });

let unmount = () => {};
const cleanup = () => unmount();

// Unovis draws in an animation frame, and a mounted part in the next tick.
beforeEach(() => void vi.useFakeTimers({ toFake: ['requestAnimationFrame', 'cancelAnimationFrame'] }));
afterEach(() => {
    vi.useRealTimers();
    vi.restoreAllMocks();
    page.props.panel = panel;
});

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

async function draw(data: Chart, { groups = false, catalogUrl = english, withTotals = false } = {}) {
    page.props.panel = { ...panel!, catalogUrl } as typeof panel;
    const options = { interval: data.interval, locale: 'en-US', timeZone: 'UTC' };
    const mounted = render(
        () => () =>
            h(ChartDrawing, {
                data,
                name: 'Posts',
                groups,
                marks: ['red', 'green', 'blue'],
                partial: (row) => isPartialBucket(data, row),
                format: {
                    label: (label) => formatBucket(String(label), options),
                    longLabel: (label) => formatBucket(String(label), { ...options, style: 'long' }),
                    value: (value) => formatNumber(value, { locale: 'en-US', ...data.yAxis }) ?? '',
                    number: (value) => formatNumber(value, { locale: 'en-US' }) ?? '',
                },
                withTotals,
            }),
    );
    unmount = mounted.unmount;
    await vi.advanceTimersByTimeAsync(100);
    return mounted.container;
}

const marks = <Drawn extends SVGElement>(container: Element, selector: string) => [
    ...container.querySelectorAll<Drawn>(selector),
];
const attributes = (elements: Element[], name: string) => elements.map((element) => element.getAttribute(name));
// Unovis's doughnut has labels of its own, which stay empty.
const written = (container: Element) => marks(container, 'text').filter((text) => text.textContent !== '');
const texts = (container: Element) => written(container).map((text) => text.textContent);
const labels = (container: Element) =>
    marks(container, `[${CHART_LABELS_HOOK}]`).map(
        (label) => [label.textContent, Number(label.getAttribute('x'))] as const,
    );

describe('ChartDrawing', () => {
    it('writes its category labels short and its values in its number format', async () => {
        const container = await draw({ ...weekly, yAxis: { currency: 'USD' } });
        expect(labels(container).map(([text]) => text)).toEqual(['Nov 16', 'Nov 23', 'Nov 30']);
        expect(container.textContent).toContain('$3.00');
    });

    it('draws its first bucket at the inline start, on a right-to-left page too', async () => {
        const [[, first], [, second]] = labels(await draw(weekly));
        expect(first).toBeLessThan(second);
        cleanup();
        const [[, last], [, before]] = labels(await draw(weekly, { catalogUrl: rightToLeft }));
        expect(last).toBeGreaterThan(before);
    });

    it('stands each bar over its label, on a right-to-left page too', async () => {
        for (const catalogUrl of [english, rightToLeft]) {
            const container = await draw(weekly, { catalogUrl });
            const groups = marks(container, `.${VisGroupedBarSelectors.barGroup}`);
            const [plot] = attributes([groups[0].parentElement!], 'transform');
            const placeOf = (transform: string | null) => Number(/translate\((-?[\d.]+)/.exec(transform!)![1]);
            const places = attributes(groups, 'transform').map((group) => placeOf(group) + placeOf(plot));
            expect(places.map(Math.round)).toEqual(labels(container).map(([, x]) => Math.round(x)));
            cleanup();
        }
    });

    it('writes the total of each stack over it, in place of an axis of values', async () => {
        const container = await draw({ ...weekly, datasets: two, stacked: true }, { withTotals: true });
        expect(texts(container)).toEqual(['Nov 16', 'Nov 23', 'Nov 30', '3', '3', '7']);
    });

    it('names every bar of a horizontal chart whose rows hold a line of text each', async () => {
        vi.spyOn(Element.prototype, 'clientWidth', 'get').mockReturnValue(320);
        vi.spyOn(Element.prototype, 'clientHeight', 'get').mockReturnValue(240);
        const names = Array.from({ length: 10 }, (_, index) => `Product ${index}`);
        const chart = await draw({
            type: 'bar',
            horizontal: true,
            labels: names,
            datasets: [{ label: 'Units', data: names.map((_, index) => index + 1) }],
        });
        expect(labels(chart).map(([text]) => text)).toEqual(names);
    });

    it('leaves a pie, whose values its table lists, out of the tab order', async () => {
        const chart = await draw({
            type: 'pie',
            labels: ['Zebra', 'Ant'],
            datasets: [{ label: 'Posts', data: [3, 5] }],
        });
        expect(chart.querySelectorAll('[tabindex="0"]')).toHaveLength(0);
    });

    it("writes a slice's value beside it, unless the slice is too thin for it", async () => {
        const chart = await draw({
            type: 'pie',
            labels: ['News', 'Tips', 'Guides'],
            datasets: [{ label: 'Posts', data: [60, 1, 39] }],
        });
        expect(texts(chart)).toEqual(['60', '39']);
    });

    it('keeps the value of a slice at the top within the chart, a line of text from its edge', async () => {
        for (const type of ['pie', 'doughnut', 'polarArea'] as const) {
            const chart = await draw({
                type,
                labels: ['News', 'Tips', 'Guides'],
                datasets: [{ label: 'Posts', data: [5, 90, 5] }],
            });
            const values = written(chart);
            expect(values).toHaveLength(3);
            for (const value of values) expect(Number(value.getAttribute('y')), type).toBeGreaterThanOrEqual(8);
            cleanup();
        }
    });

    it("shows a category's values under the pointer, and a slice's", async () => {
        const container = await draw({ ...weekly, datasets: two });
        const tooltip = () => container.querySelector('[data-slot="chart-tooltip"]')?.textContent;
        const [, [, second]] = labels(container);
        await fireEvent.mouseMove(screen.getByRole('application'), { clientX: second, clientY: 60 });
        expect(tooltip()).toBe('Nov 23, 2026News2Guides1');
        cleanup();
        const pie = await draw({
            type: 'pie',
            labels: ['News', 'Tips'],
            datasets: [{ label: 'Posts', data: [3, 1] }],
        });
        await fireEvent.mouseMove(screen.getByRole('img'), { clientX: 200, clientY: 110 });
        expect(pie.querySelector('[data-slot="chart-tooltip"]')?.textContent).toBe('News3');
    });

    it('opens the records behind a bar or a slice, and shows a pointer over one that has them', async () => {
        const visit = vi.spyOn(router, 'visit').mockImplementation(() => {});
        const open = async (chart: HTMLElement, at: { clientX: number; clientY: number }) => {
            visit.mockClear();
            await fireEvent.mouseMove(chart, at);
            await fireEvent.pointerDown(chart, at);
            await fireEvent.click(chart, at);
            expect(chart.classList.contains('cursor-pointer')).toBe(visit.mock.lastCall !== undefined);
            return visit.mock.lastCall?.[0];
        };
        const urls = ['/posts?week=1', null, '/posts?week=3'];
        const container = await draw({ ...weekly, datasets: [{ ...weekly.datasets[0], urls }] });
        const chart = screen.getByRole('application');
        const [first, second] = labels(container).map(([, x]) => x);
        // Near the base line, and over the first bar.
        expect(await open(chart, { clientX: first, clientY: 150 })).toBe(urls[0]);
        expect(await open(chart, { clientX: first, clientY: 20 })).toBeUndefined();
        expect(await open(chart, { clientX: second, clientY: 150 })).toBeUndefined();
        cleanup();
        await draw({ type: 'pie', labels: ['News', 'Tips'], datasets: [{ label: 'Posts', data: [3, 1], urls }] });
        const pie = screen.getByRole('img');
        expect(await open(pie, { clientX: 200, clientY: 110 })).toBe(urls[0]);
        expect(await open(pie, { clientX: 130, clientY: 80 })).toBeUndefined();
        expect(await open(pie, { clientX: 2, clientY: 2 })).toBeUndefined();
    });

    it('labels the spokes of a radar', async () => {
        const container = await draw({
            type: 'radar',
            labels: ['News', 'Guides', 'Opinion'],
            datasets: two,
        });
        expect(labels(container).map(([text]) => text)).toEqual(['News', 'Guides', 'Opinion']);
    });
});
