import { describe, expect, it } from 'vitest';
import { ownMaxValue, progressBar } from './progress';

describe('progressBar', () => {
    it('fills toward its maximum, in success once it is full', () => {
        expect(progressBar(6, 80)).toEqual({ value: 6, max: 80, color: 'primary' });
        expect(progressBar(80, 80)).toEqual({ value: 80, max: 80, color: 'success' });
        expect(progressBar(80, 80, { color: 'info' })?.color).toBe('info');
    });

    it('stays full above the maximum and empty below zero', () => {
        expect(progressBar(96, 80)).toEqual({ value: 80, max: 80, color: 'success' });
        expect(progressBar(-4, 80)).toEqual({ value: 0, max: 80, color: 'primary' });
    });

    it('is none without a value or a maximum above zero', () => {
        for (const [value, max] of [
            [null, 80],
            [undefined, 80],
            ['', 80],
            ['six', 80],
            [6, null],
            [6, undefined],
            [6, 0],
            [0, 0],
            [6, -80],
        ]) {
            expect(progressBar(value, max), `${value} of ${max}`).toBeNull();
        }
    });

    it('reads the text of an exact number', () => {
        expect(progressBar('12.50', '50.00')).toEqual({ value: 12.5, max: 50, color: 'primary' });
    });

    it('takes the color of the highest share that the value reaches', () => {
        const thresholds = [
            { from: 75, color: 'warning' as const },
            { from: 100, color: 'danger' as const },
            { from: 120, color: 'gray' as const },
        ];
        const color = (value: number, own?: 'info') => progressBar(value, 80, { color: own, thresholds })?.color;
        expect([59, 60, 80, 96].map((value) => color(value))).toEqual(['primary', 'warning', 'danger', 'gray']);
        expect(color(59, 'info')).toBe('info');
        expect(color(-1)).toBe('primary');
    });
});

it('reads a maximum by the name of its column or entry', () => {
    const row = { reserved_seats: 6, $maxValues: { reserved_seats: 80 } };
    expect(ownMaxValue(row, 'reserved_seats')).toBe(80);
    expect(ownMaxValue(row, 'capacity')).toBeUndefined();
    expect(ownMaxValue({ reserved_seats: 6 }, 'reserved_seats')).toBeUndefined();
});
