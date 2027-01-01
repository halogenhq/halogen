// @vitest-environment jsdom
import { router } from '@inertiajs/core';
import { afterEach, describe, expect, it, vi } from 'vitest';
import { cartesianShape, chartSlices, isListed, markClicks, markUrl, radarRows } from './chart-shape';
import type { Chart } from './contract.gen';

const weekly: Chart = {
    type: 'line',
    labels: ['2026-11-16', '2026-11-23', '2026-11-30'],
    datasets: [
        { label: 'News', data: [1, 2, 4] },
        { label: 'Guides', data: [2] },
    ],
};
const marks = ['red', 'green', 'blue'];
const last = (row: number) => row === 2;
const shape = (chart: Partial<Chart>, options: Partial<Parameters<typeof cartesianShape>[1]> = {}) =>
    cartesianShape(
        { ...weekly, ...chart },
        { groups: false, marks, partial: () => false, withTotals: false, ...options },
    );

describe('cartesianShape', () => {
    it('gives each label a row with the figure of every dataset', () => {
        const { rows, splits } = shape({});
        expect(rows[0]).toEqual({ row: 0, series0: 1, series1: 2 });
        expect(rows[1].series1).toBeUndefined();
        expect(splits).toBe(false);
    });

    it('sets the last stretch of a line apart, which meets the rest at the bucket before it', () => {
        const { rows, splits } = shape({}, { partial: last });
        expect(splits).toBe(true);
        expect(rows).toEqual([
            { row: 0, series0: 1, series1: 2 },
            { row: 1, series0: 2, progress0: 2 },
            { row: 2, progress0: 4 },
        ]);
        const listed = ['series0', 'progress0', 'total'].map((key) => [1, 2].map((row) => isListed(weekly, key, row)));
        expect(listed).toEqual([
            [true, true],
            [false, true],
            [false, false],
        ]);
    });

    it('pales the bar still in progress, and colours each group', () => {
        const { rows, splits } = shape({ type: 'bar' }, { partial: last, groups: true });
        expect(splits).toBe(false);
        expect(rows.map(({ fill, fillOpacity }) => [fill, fillOpacity])).toEqual([
            ['red', undefined],
            ['green', undefined],
            ['blue', 0.45],
        ]);
    });

    it('adds up the bars that say their totals, a missing figure as none', () => {
        const { rows } = shape({ type: 'bar', stacked: true }, { withTotals: true });
        expect(rows.map(({ series1, total }) => [series1, total])).toEqual([
            [2, 3],
            [0, 2],
            [0, 4],
        ]);
    });

    it('has three lines of values, and two under a highest of one', () => {
        expect(shape({}).tickCount).toBe(3);
        const ones = [
            { label: 'News', data: [1, 0, 1] },
            { label: 'Guides', data: [1, 0, 0] },
        ];
        expect(shape({ type: 'bar', datasets: ones }).tickCount).toBe(2);
        expect(shape({ type: 'bar', datasets: ones, stacked: true }).tickCount).toBe(3);
    });

    it('stacks several datasets and lays bars alone on their side', () => {
        const [news] = weekly.datasets;
        expect(shape({ stacked: true, datasets: [news] }).stacked).toBe(false);
        expect(shape({ stacked: true }).stacked).toBe(true);
        expect(shape({ horizontal: true }).horizontal).toBe(false);
        expect(shape({ type: 'bar', horizontal: true }).horizontal).toBe(true);
    });
});

describe('radarRows', () => {
    it("gives each spoke every dataset's figure", () => {
        expect(radarRows(weekly)[0]).toEqual({ row: 0, series0: 1, series1: 2 });
    });
});

describe('chartSlices', () => {
    const posts: Chart = { type: 'pie', labels: ['News', 'Guides'], datasets: [{ label: 'Posts', data: [10, 5] }] };
    const sizes = (chart: Chart) => chartSlices(chart, marks).map(({ size, reach }) => [size, reach]);

    it("sizes a pie's slices by their figures, and a polar area's by their length", () => {
        expect(sizes(posts)).toEqual([
            [10, 1],
            [5, 1],
        ]);
        expect(sizes({ ...posts, type: 'polarArea' })).toEqual([
            [1, 1],
            [1, 0.5],
        ]);
    });

    it('draws a polar area without a figure as nothing', () => {
        const none = { ...posts, type: 'polarArea' as const, datasets: [{ label: 'Posts', data: [0, 0] }] };
        expect(sizes(none)).toEqual([
            [1, 0],
            [1, 0],
        ]);
    });
});

describe('markUrl', () => {
    it("gives the address of a dataset's value, and none where it has no list", () => {
        const chart = {
            ...weekly,
            datasets: [weekly.datasets[0], { label: 'Guides', data: [2, 3], urls: [null, '/a'] }],
        };
        expect([0, 1, 2].map((row) => markUrl(chart, 1, row))).toEqual([undefined, '/a', undefined]);
        expect(markUrl(chart, 0, 1)).toBeUndefined();
    });
});

describe('markClicks', () => {
    afterEach(() => void vi.restoreAllMocks());

    const visits = () => vi.spyOn(router, 'visit').mockImplementation(() => {});
    const tap = ({ press, open }: ReturnType<typeof markClicks>, row: number, pointer = 'touch') => {
        press(pointer);
        open(`/posts?row=${row}`, row, new MouseEvent('click'));
    };

    it('opens the records with a click of the mouse, in a tab of their own with a modifier', () => {
        const visit = visits();
        const tab = vi.spyOn(window, 'open').mockReturnValue(null);
        const clicks = markClicks();
        tap(clicks, 1, 'mouse');
        expect(visit).toHaveBeenCalledExactlyOnceWith('/posts?row=1');
        clicks.open('/posts', 1, new MouseEvent('click', { metaKey: true }));
        expect(visit).toHaveBeenCalledOnce();
        expect(tab).toHaveBeenCalledExactlyOnceWith('/posts', '_blank', 'noopener');
    });

    it('opens them with the second tap on the same row, as the first one shows the value', () => {
        const visit = visits();
        const clicks = markClicks();
        tap(clicks, 1);
        tap(clicks, 2);
        expect(visit).not.toHaveBeenCalled();
        // A tap beside the marks.
        clicks.press('touch');
        tap(clicks, 2);
        expect(visit).not.toHaveBeenCalled();
        tap(clicks, 2);
        expect(visit).toHaveBeenCalledExactlyOnceWith('/posts?row=2');
    });
});
