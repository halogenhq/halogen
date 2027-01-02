import { describe, expect, it } from 'vitest';
import { formatValue, replaceValues } from './formatted-value';

describe('formatValue', () => {
    const options = { locale: 'en', timeZone: 'Asia/Ho_Chi_Minh', now: Date.parse('2026-12-17T12:30:00Z') };
    const unit = (value: number, name: string, digits: number) =>
        new Intl.NumberFormat('en', { style: 'unit', unit: name, maximumFractionDigits: digits }).format(value);
    const duration = (parts: Partial<Record<Intl.DurationFormatUnit, number>>) =>
        new Intl.DurationFormat('en', { style: 'short' }).format(parts).replace(/(\d) /g, '$1\u00a0');

    it('writes a moment as its format says, in the time zone', () => {
        const at = '2026-12-17T09:30:00Z';
        expect(formatValue(at, { type: 'moment', format: 'since' }, options)).toBe(
            new Intl.RelativeTimeFormat('en', { numeric: 'auto' }).format(-3, 'hour'),
        );
        expect(formatValue(at, { type: 'moment', format: 'time' }, options)).toBe(
            new Date(at).toLocaleString('en', { timeStyle: 'short', timeZone: 'Asia/Ho_Chi_Minh' }),
        );
    });

    it('writes a size in the largest unit of 1,000 that keeps it at one or more', () => {
        expect(formatValue(1_250_000_000, { type: 'bytes' }, options)).toBe(unit(1.25, 'gigabyte', 1));
        expect([0, 1, 512].map((size) => formatValue(size, { type: 'bytes' }, options))).toEqual([
            '0 bytes',
            '1 byte',
            '512 bytes',
        ]);
        expect(formatValue(3e18, { type: 'bytes' }, options)).toBe(unit(3000, 'petabyte', 1));
    });

    it('writes a length of time in its largest unit and the one below it', () => {
        expect(formatValue(7_503, { type: 'duration' }, options)).toBe(duration({ hours: 2, minutes: 5 }));
        expect(formatValue(90_061, { type: 'duration' }, options)).toBe(duration({ days: 1, hours: 1 }));
        expect(formatValue(86_405, { type: 'duration' }, options)).toBe(duration({ days: 1 }));
        expect(formatValue(0.35, { type: 'duration' }, options)).toBe(duration({ milliseconds: 350 }));
        expect(formatValue(0, { type: 'duration' }, options)).not.toBe('');
    });

    it('keeps the number of a length of time with its unit on one line', () => {
        expect(formatValue(7_503, { type: 'duration' }, options)).toBe('2\u00a0hr, 5\u00a0min');
    });

    it('writes nothing for a value of another kind', () => {
        expect(formatValue(12, { type: 'moment', format: 'date' }, options)).toBeNull();
        expect(formatValue('12', { type: 'bytes' }, options)).toBeNull();
        expect(formatValue(-1, { type: 'duration' }, options)).toBeNull();
    });
});

describe('replaceValues', () => {
    it('writes each value in place of its name, and keeps a name that has none', () => {
        const values = {
            size: { value: 2_000, format: { type: 'bytes' } },
            took: { value: 'soon', format: { type: 'duration' } },
        } as const;
        const text = replaceValues('Takes :size, in :took, :count', values, { locale: 'en' });
        expect(text).toBe(
            `Takes ${new Intl.NumberFormat('en', { style: 'unit', unit: 'kilobyte' }).format(2)}, in :took, :count`,
        );
        expect(replaceValues('Takes :size', undefined, { locale: 'en' })).toBe('Takes :size');
    });
});
