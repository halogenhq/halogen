import { describe, expect, it } from 'vitest';
import { barAt, cartesianLayout, type Point } from './chart-layout';
import { cartesianShape } from './chart-shape';
import type { Chart } from './contract.gen';

const text = (value: unknown) => String(value);
const format = { label: text, longLabel: text, value: text, number: text };

function barsOf(chart: Partial<Chart>, { rtl = false, withTotals = false } = {}) {
    const data: Chart = {
        type: 'bar',
        labels: ['Mon', 'Tue'],
        datasets: [
            { label: 'News', data: [2, 4] },
            { label: 'Guides', data: [4] },
        ],
        ...chart,
    };
    const shape = cartesianShape(data, { groups: false, marks: ['red', 'green'], partial: () => false, withTotals });
    const size = { width: 400, height: 240 };
    const layout = cartesianLayout({ chart: data, shape, size, rtl, measure: () => 20, format, withTotals });
    return { layout, at: (point: Point) => barAt(layout, shape, withTotals, point) };
}

describe('barAt', () => {
    it('finds each bar of a group beside the next, and none over them or where a figure is missing', () => {
        const { layout, at } = barsOf({});
        const [middle, next] = [layout.categoryAt(0), layout.categoryAt(1)];
        const low = layout.valueAt(1);
        expect(at({ x: middle - 20, y: low })).toEqual({ index: 0, row: 0 });
        expect(at({ x: middle + 20, y: low })).toEqual({ index: 1, row: 0 });
        expect(at({ x: middle - 20, y: layout.valueAt(3) })).toBeUndefined();
        expect(at({ x: next + 20, y: low })).toBeUndefined();
        expect(at({ x: layout.plot.left + 1, y: low })).toBeUndefined();
        expect(at({ x: 0, y: low })).toBeUndefined();
    });

    it('finds the part of a stack', () => {
        for (const withTotals of [false, true]) {
            const { layout, at } = barsOf({ stacked: true }, { withTotals });
            const x = layout.categoryAt(0);
            const parts = [1, 3, 5].map((value) => at({ x, y: layout.valueAt(value) })?.index);
            expect(parts).toEqual([0, 1, 1]);
        }
    });

    it('finds a horizontal bar, from the right on a right-to-left page', () => {
        for (const rtl of [false, true]) {
            const { layout, at } = barsOf({ horizontal: true }, { rtl });
            const y = layout.categoryAt(1) - 10;
            expect(at({ x: layout.valueAt(3), y })).toEqual({ index: 0, row: 1 });
        }
    });
});
