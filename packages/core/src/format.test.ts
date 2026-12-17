import { describe, expect, it } from 'vitest';
import type { NumberFormat } from './contract.gen';
import { formatDate, formatNumber, formatValue, limitWords, replaceValues, splitList } from './format';

const number = (value: number, options: Intl.NumberFormatOptions) => new Intl.NumberFormat('en', options).format(value);

describe('formatNumber', () => {
    it('shows a number with its decimal places', () => {
        expect(formatNumber(1234.5, { locale: 'en', decimalPlaces: 2 })).toBe(
            number(1234.5, { minimumFractionDigits: 2, maximumFractionDigits: 2 }),
        );
        expect(formatNumber(1234.5, { locale: 'en' })).toBe(number(1234.5, {}));
    });

    it('shows money in its currency, with the currency’s decimal places unless told otherwise', () => {
        expect(formatNumber(1234.5, { locale: 'en', currency: 'EUR' })).toBe(
            number(1234.5, { style: 'currency', currency: 'EUR' }),
        );
        expect(formatNumber('1234.5', { locale: 'en', currency: 'JPY' })).toBe(
            number(1234.5, { style: 'currency', currency: 'JPY' }),
        );
        expect(formatNumber(3, { locale: 'en', currency: 'USD', decimalPlaces: 0 })).toBe(
            number(3, { style: 'currency', currency: 'USD', maximumFractionDigits: 0 }),
        );
    });

    it('shows a decimal’s every digit, past what a number keeps', () => {
        const options = { minimumFractionDigits: 2, maximumFractionDigits: 2 };
        expect(formatNumber('12345678901234567.89', { locale: 'en', decimalPlaces: 2 })).toBe(
            new Intl.NumberFormat('en', options).format('12345678901234567.89'),
        );
        expect(formatNumber('12345678901234567.89', { locale: 'en', decimalPlaces: 2 })).not.toBe(
            number(Number('12345678901234567.89'), options),
        );
    });

    it('divides an amount, exactly when it is a decimal’s text and the divisor a power of ten', () => {
        const money = { style: 'currency', currency: 'USD' } as const;
        expect(formatNumber(125050, { locale: 'en', currency: 'USD', divideBy: 100 })).toBe(number(1250.5, money));
        expect(formatNumber('12345678901234567', { locale: 'en', currency: 'USD', divideBy: 100 })).toBe(
            new Intl.NumberFormat('en', money).format('123456789012345.67'),
        );
        expect(formatNumber('-5', { locale: 'en', decimalPlaces: 3, divideBy: 1000 })).toBe(
            number(-0.005, { minimumFractionDigits: 3, maximumFractionDigits: 3 }),
        );
        expect(formatNumber(10, { locale: 'en', divideBy: 4 })).toBe(number(2.5, {}));
    });

    it('writes a number in the locale it is given, and in its short form', () => {
        expect(formatNumber(1250000, { locale: 'vi-VN', currency: 'VND' })).toBe(
            new Intl.NumberFormat('vi-VN', { style: 'currency', currency: 'VND' }).format(1250000),
        );
        expect(formatNumber(1250000, { locale: 'en', compact: true })).toBe(number(1250000, { notation: 'compact' }));
        expect(formatNumber(1250000, { locale: 'en-US', compact: true })).toBe('1.3M');
    });

    it("writes a number in the panel's locale, whatever the viewer's, unless the format names its own (U11)", () => {
        expect(formatNumber(1234.5, { locale: 'de-DE', decimalPlaces: 2 })).toBe('1.234,50');
        const own: NumberFormat = { decimalPlaces: 2, locale: 'en-US' };
        expect(formatNumber(1234.5, { locale: 'de-DE', ...own })).toBe('1,234.50');
    });

    it('formats nothing that isn’t a number', () => {
        for (const value of ['', ' ', 'abc', null, undefined, true, [1], Number.NaN]) {
            expect(formatNumber(value, { locale: 'en' })).toBeNull();
        }
    });
});

describe('formatDate', () => {
    it('writes a date in the locale it is given, whatever the browser’s', () => {
        const date = formatDate('2026-03-04', { format: 'date', locale: 'vi' });
        expect(date?.text).toBe(new Date('2026-03-04').toLocaleString('vi', { dateStyle: 'medium', timeZone: 'UTC' }));
        const now = Date.parse('2026-03-04T12:00:00Z');
        expect(formatDate('2026-03-01T12:00:00Z', { format: 'since', locale: 'vi', now })?.text).toBe(
            new Intl.RelativeTimeFormat('vi', { numeric: 'auto' }).format(-3, 'day'),
        );
    });

    it('shows a calendar date as the day it names', () => {
        const date = formatDate('2026-03-04', { format: 'date' });
        expect(date?.machine).toBe('2026-03-04');
        expect(date?.text).toBe(
            new Date('2026-03-04').toLocaleString(undefined, { dateStyle: 'medium', timeZone: 'UTC' }),
        );
    });

    it('shows how long ago a moment was', () => {
        const now = Date.parse('2026-03-04T12:00:00Z');
        expect(formatDate('2026-03-01T12:00:00Z', { format: 'since', now })?.text).toBe(
            new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' }).format(-3, 'day'),
        );
    });

    it('shows a moment in the time zone it is given, whatever the browser’s', () => {
        const options = { dateStyle: 'medium', timeStyle: 'short', timeZone: 'Asia/Ho_Chi_Minh' } as const;
        const date = formatDate('2026-03-04T20:00:00Z', { format: 'dateTime', timeZone: 'Asia/Ho_Chi_Minh' });
        expect(date?.text).toBe(new Date('2026-03-04T20:00:00Z').toLocaleString(undefined, options));
        expect(date?.machine).toBe('2026-03-04T20:00:00.000Z');
        const day = formatDate('2026-03-04', { format: 'date', timeZone: 'America/Los_Angeles' });
        expect(day?.text, 'a calendar date keeps its day in any zone').toBe(
            new Date('2026-03-04').toLocaleString(undefined, { dateStyle: 'medium', timeZone: 'UTC' }),
        );
    });

    it('shows a wall time’s clock in any zone, and how long ago it was in the panel’s', () => {
        const options = { dateStyle: 'medium', timeStyle: 'short', timeZone: 'UTC' } as const;
        const wall = formatDate('2026-03-04T09:30:00', { format: 'dateTime', timeZone: 'Asia/Ho_Chi_Minh' });
        expect(wall?.text).toBe(new Date('2026-03-04T09:30:00Z').toLocaleString(undefined, options));
        expect(wall?.machine).toBe('2026-03-04T09:30:00');
        const now = Date.parse('2026-03-04T04:30:00Z');
        expect(formatDate('2026-03-04T09:30:00', { format: 'since', timeZone: 'Asia/Ho_Chi_Minh', now })?.text).toBe(
            new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' }).format(-2, 'hour'),
        );
    });

    it('writes the date and the time at the lengths it is given', () => {
        const date = formatDate('2026-03-04T20:00:00Z', {
            format: 'dateTime',
            timeZone: 'UTC',
            dateStyle: 'long',
            timeStyle: 'medium',
        });
        expect(date?.text).toBe(
            new Date('2026-03-04T20:00:00Z').toLocaleString(undefined, {
                dateStyle: 'long',
                timeStyle: 'medium',
                timeZone: 'UTC',
            }),
        );
        expect(formatDate('2026-03-04T20:00:00Z', { format: 'time', timeZone: 'UTC', timeStyle: 'full' })?.text).toBe(
            new Date('2026-03-04T20:00:00Z').toLocaleString(undefined, { timeStyle: 'full', timeZone: 'UTC' }),
        );
    });

    it('formats nothing that isn’t a date', () => {
        expect(formatDate('soon', { format: 'dateTime' })).toBeNull();
    });
});

describe('formatValue', () => {
    const options = { locale: 'en', timeZone: 'Asia/Ho_Chi_Minh', now: Date.parse('2026-12-17T12:30:00Z') };
    const unit = (value: number, name: string, digits: number) =>
        new Intl.NumberFormat('en', { style: 'unit', unit: name, maximumFractionDigits: digits }).format(value);
    const duration = (parts: Partial<Record<Intl.DurationFormatUnit, number>>) =>
        new Intl.DurationFormat('en', { style: 'short' }).format(parts);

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
        expect(formatValue(512, { type: 'bytes' }, options)).toBe(unit(512, 'byte', 0));
        expect(formatValue(0, { type: 'bytes' }, options)).toBe(unit(0, 'byte', 0));
        expect(formatValue(3e18, { type: 'bytes' }, options)).toBe(unit(3000, 'petabyte', 1));
    });

    it('writes a length of time in its largest unit and the one below it', () => {
        expect(formatValue(7_503, { type: 'duration' }, options)).toBe(duration({ hours: 2, minutes: 5 }));
        expect(formatValue(90_061, { type: 'duration' }, options)).toBe(duration({ days: 1, hours: 1 }));
        expect(formatValue(86_405, { type: 'duration' }, options)).toBe(duration({ days: 1 }));
        expect(formatValue(0.35, { type: 'duration' }, options)).toBe(duration({ milliseconds: 350 }));
        expect(formatValue(0, { type: 'duration' }, options)).not.toBe('');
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

describe('limitWords', () => {
    it('keeps the first words, and cuts the rest with an ellipsis', () => {
        expect(limitWords('What a year of Rust services taught us.', 3)).toEqual({ text: 'What a year…', cut: true });
        expect(limitWords('Rust, in production.', 2)).toEqual({ text: 'Rust, in…', cut: true });
        expect(limitWords('Two words', 2)).toEqual({ text: 'Two words', cut: false });
    });
});

describe('splitList', () => {
    it('splits text into its items, without spaces and empty items', () => {
        expect(splitList('rust, ops,, async ', ',')).toEqual(['rust', 'ops', 'async']);
        expect(splitList('', ',')).toEqual([]);
    });
});
