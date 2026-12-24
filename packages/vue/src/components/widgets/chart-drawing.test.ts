// @vitest-environment jsdom
import { CHART_LABELS_HOOK, formatNumber, type Chart } from '@halogenhq/core';
import { formatBucket, isPartialBucket } from '@halogenhq/core/chart';
import { fireEvent, screen } from '@testing-library/vue';
import {
    VisAreaSelectors,
    VisDonutSelectors,
    VisGroupedBarSelectors,
    VisLineSelectors,
    VisStackedBarSelectors,
} from '@unovis/vue';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { h } from 'vue';
import ChartDrawing from '@/components/widgets/chart/chart-drawing.vue';
import { fitted, niceTicks, shownTicks } from '@/components/widgets/chart/drawing/scale';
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
const styles = (elements: SVGElement[], name: string) =>
    elements.map((element) => element.style.getPropertyValue(name));
const attributes = (elements: Element[], name: string) => elements.map((element) => element.getAttribute(name));
// Unovis's doughnut has labels of its own, which stay empty.
const written = (container: Element) => marks(container, 'text').filter((text) => text.textContent !== '');
const texts = (container: Element) => written(container).map((text) => text.textContent);
const labels = (container: Element) =>
    marks(container, `[${CHART_LABELS_HOOK}]`).map(
        (label) => [label.textContent, Number(label.getAttribute('x'))] as const,
    );
const bars = (container: Element) => marks(container, `.${VisGroupedBarSelectors.bar}`);
const lines = (container: Element) => marks(container, `.${VisLineSelectors.linePath}`);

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

    it('draws the bucket still in progress paler', async () => {
        expect(styles(bars(await draw(weekly)), 'opacity')).toEqual(['1', '1', '0.45']);
    });

    it('dashes the line to the bucket still in progress, to a hollow dot at it alone', async () => {
        const container = await draw({ ...weekly, type: 'line' });
        expect(styles(lines(container), 'stroke-dasharray')).toEqual(['', '4 4']);
        expect(attributes(marks(container, 'circle'), 'fill')).toEqual(['var(--card)']);
        cleanup();
        expect(lines(await draw({ ...weekly, type: 'line', partial: false }))).toHaveLength(1);
    });

    it('leaves the part of an area that is still in progress without a fill', async () => {
        const areas = marks(await draw({ ...weekly, type: 'area' }), `.${VisAreaSelectors.area}`);
        expect(styles(areas, 'opacity')).toEqual(['0.4', '0']);
    });

    it('rounds the outer corners of a stack alone', async () => {
        const stacked = marks(
            await draw({
                ...weekly,
                labels: weekly.labels.slice(0, 1),
                datasets: two,
                stacked: true,
                partial: false,
            }),
            `.${VisStackedBarSelectors.bar}`,
        );
        // The clip passes the edge that two bars share, which would show the card between them.
        expect(styles(stacked, 'clip-path')).toEqual([
            'inset(-1px 0px 0px round 0px 0px 4px 4px)',
            'inset(0px 0px -1px round 4px 4px 0px 0px)',
        ]);
    });

    it('writes the total of each stack over it, in place of an axis of values', async () => {
        const container = await draw({ ...weekly, datasets: two, stacked: true }, { withTotals: true });
        expect(texts(container)).toEqual(['Nov 16', 'Nov 23', 'Nov 30', '3', '3', '7']);
    });

    it("colours each group of one series by a column, as a pie its slices, and a trend's bars alike", async () => {
        const sections: Chart = {
            type: 'bar',
            labels: ['News', 'Guides'],
            datasets: [{ label: 'Posts', data: [3, 5] }],
        };
        expect(styles(bars(await draw(sections, { groups: true })), 'fill')).toEqual(['red', 'green']);
        cleanup();
        expect(styles(bars(await draw(sections)), 'fill')).toEqual(['red', 'red']);
        cleanup();
        const slices = marks(await draw({ ...sections, type: 'pie' }), `.${VisDonutSelectors.segment}`);
        // Unovis draws the largest slice first.
        expect(styles(slices, 'fill')).toEqual(['green', 'red']);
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

    it('steps through its categories by the keyboard, with each value once in its format', async () => {
        const container = await draw({
            ...weekly,
            type: 'line',
            datasets: two,
            yAxis: { currency: 'USD' },
        });
        const chart = screen.getByRole('application', { name: 'Posts' });
        const tooltip = () => container.querySelector('[data-slot="chart-tooltip"]')?.textContent;
        await fireEvent.focus(chart);
        expect(tooltip()).toBe('Nov 16, 2026News$1.00Guides$2.00');
        await fireEvent.keyDown(chart, { key: 'ArrowRight' });
        expect(tooltip()).toBe('Nov 23, 2026News$2.00Guides$1.00');
        await fireEvent.keyDown(chart, { key: 'ArrowRight' });
        expect(tooltip()).toBe('Nov 30, 2026 (so far)News$4.00Guides$3.00');
        await fireEvent.blur(chart);
        expect(tooltip()).toBeUndefined();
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

    it('is a picture named after the chart where it has no categories to step through', async () => {
        const points = [{ x: 1, y: 2, r: 3 }];
        const kinds: Chart[] = [
            { type: 'polarArea', labels: ['News'], datasets: [{ label: 'Posts', data: [3] }] },
            { type: 'bubble', labels: [], datasets: [{ label: 'Posts', points }] },
            { type: 'scatter', labels: [], datasets: [{ label: 'Posts', points }] },
        ];
        for (const data of kinds) {
            await draw(data);
            expect(screen.getByRole('img', { name: 'Posts' }).getAttribute('tabindex')).toBeNull();
            cleanup();
        }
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

describe('the scale', () => {
    it('has even ticks around zero', () => {
        expect(niceTicks([0, 5], 3, true)).toEqual([0, 3, 6]);
        expect(niceTicks([0, 0], 2, true)).toEqual([0, 1]);
        expect(niceTicks([-3, 4], 3, true)).toEqual([-4, 0, 4]);
        expect(niceTicks([-3, 1], 2, true)).toEqual([-3, 0, 3]);
        expect(niceTicks([0, 0.7], 5, false)).toEqual([0, 0.2, 0.4, 0.6, 0.8]);
    });

    it('keeps the last label, moved in from the edge, and leaves out those that it would touch', () => {
        const ticks = [0, 50, 100].map((at) => ({ value: at, text: '', at }));
        const room = { length: 100, gap: 10, sizeOf: () => 40 };
        expect(shownTicks(ticks, room).map(({ at }) => at)).toEqual([80]);
        expect(shownTicks(ticks, { ...room, sizeOf: () => 20 }).map(({ at }) => at)).toEqual([50, 90]);
    });

    it('cuts a long label with an ellipsis', () => {
        expect(fitted('Subscribers', 5, (text) => text.length)).toBe('Subs…');
    });
});
