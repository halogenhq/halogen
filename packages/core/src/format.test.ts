import { describe, expect, it } from 'vitest';
import { formatDate, formatNumber, limitWords, splitList } from './format';

const number = (value: number, options: Intl.NumberFormatOptions) => new Intl.NumberFormat('en', options).format(value);

describe('formatNumber', () => {
    it('shows a number with its decimal places', () => {
        expect(formatNumber(1234.5, { decimalPlaces: 2 }, 'en')).toBe(
            number(1234.5, { minimumFractionDigits: 2, maximumFractionDigits: 2 }),
        );
        expect(formatNumber(1234.5, {}, 'en')).toBe(number(1234.5, {}));
    });

    it('shows money in its currency, with the currency’s decimal places unless told otherwise', () => {
        expect(formatNumber(1234.5, { currency: 'EUR' }, 'en')).toBe(
            number(1234.5, { style: 'currency', currency: 'EUR' }),
        );
        expect(formatNumber('1234.5', { currency: 'JPY' }, 'en')).toBe(
            number(1234.5, { style: 'currency', currency: 'JPY' }),
        );
        expect(formatNumber(3, { currency: 'USD', decimalPlaces: 0 }, 'en')).toBe(
            number(3, { style: 'currency', currency: 'USD', maximumFractionDigits: 0 }),
        );
    });

    it('shows a decimal’s every digit, past what a number keeps', () => {
        const options = { minimumFractionDigits: 2, maximumFractionDigits: 2 };
        expect(formatNumber('12345678901234567.89', { decimalPlaces: 2 }, 'en')).toBe(
            new Intl.NumberFormat('en', options).format('12345678901234567.89'),
        );
        expect(formatNumber('12345678901234567.89', { decimalPlaces: 2 }, 'en')).not.toBe(
            number(Number('12345678901234567.89'), options),
        );
    });

    it('divides an amount, exactly when it is a decimal’s text and the divisor a power of ten', () => {
        const money = { style: 'currency', currency: 'USD' } as const;
        expect(formatNumber(125050, { currency: 'USD', divideBy: 100 }, 'en')).toBe(number(1250.5, money));
        expect(formatNumber('12345678901234567', { currency: 'USD', divideBy: 100 }, 'en')).toBe(
            new Intl.NumberFormat('en', money).format('123456789012345.67'),
        );
        expect(formatNumber('-5', { decimalPlaces: 3, divideBy: 1000 }, 'en')).toBe(
            number(-0.005, { minimumFractionDigits: 3, maximumFractionDigits: 3 }),
        );
        expect(formatNumber(10, { divideBy: 4 }, 'en')).toBe(number(2.5, {}));
    });

    it('writes a number in its own locale and in its short form', () => {
        expect(formatNumber(1250000, { currency: 'VND', locale: 'vi-VN' }, 'en')).toBe(
            new Intl.NumberFormat('vi-VN', { style: 'currency', currency: 'VND' }).format(1250000),
        );
        expect(formatNumber(1250000, { compact: true }, 'en')).toBe(number(1250000, { notation: 'compact' }));
        expect(formatNumber(1250000, { compact: true, locale: 'en-US' }, 'en')).toBe('1.3M');
    });

    it("writes a number in the panel's locale, whatever the viewer's, unless the format names its own (U11)", () => {
        expect(formatNumber(1234.5, { decimalPlaces: 2 }, 'de-DE')).toBe('1.234,50');
        expect(formatNumber(1234.5, { decimalPlaces: 2, locale: 'en-US' }, 'de-DE')).toBe('1,234.50');
    });

    it('formats nothing that isn’t a number', () => {
        for (const value of ['', ' ', 'abc', null, undefined, true, [1], Number.NaN]) {
            expect(formatNumber(value, {}, 'en')).toBeNull();
        }
    });
});

describe('formatDate', () => {
    it('writes a date in the locale it is given, whatever the browser’s', () => {
        const date = formatDate('date', '2026-03-04', { locale: 'vi' });
        expect(date?.text).toBe(new Date('2026-03-04').toLocaleString('vi', { dateStyle: 'medium', timeZone: 'UTC' }));
        const now = Date.parse('2026-03-04T12:00:00Z');
        expect(formatDate('since', '2026-03-01T12:00:00Z', { locale: 'vi', now })?.text).toBe(
            new Intl.RelativeTimeFormat('vi', { numeric: 'auto' }).format(-3, 'day'),
        );
    });

    it('shows a calendar date as the day it names', () => {
        const date = formatDate('date', '2026-03-04');
        expect(date?.machine).toBe('2026-03-04');
        expect(date?.text).toBe(
            new Date('2026-03-04').toLocaleString(undefined, { dateStyle: 'medium', timeZone: 'UTC' }),
        );
    });

    it('shows how long ago a moment was', () => {
        const now = Date.parse('2026-03-04T12:00:00Z');
        expect(formatDate('since', '2026-03-01T12:00:00Z', { now })?.text).toBe(
            new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' }).format(-3, 'day'),
        );
    });

    it('shows a moment in the time zone it is given, whatever the browser’s', () => {
        const options = { dateStyle: 'medium', timeStyle: 'short', timeZone: 'Asia/Ho_Chi_Minh' } as const;
        const date = formatDate('dateTime', '2026-03-04T20:00:00Z', { timeZone: 'Asia/Ho_Chi_Minh' });
        expect(date?.text).toBe(new Date('2026-03-04T20:00:00Z').toLocaleString(undefined, options));
        expect(date?.machine).toBe('2026-03-04T20:00:00.000Z');
        const day = formatDate('date', '2026-03-04', { timeZone: 'America/Los_Angeles' });
        expect(day?.text, 'a calendar date keeps its day in any zone').toBe(
            new Date('2026-03-04').toLocaleString(undefined, { dateStyle: 'medium', timeZone: 'UTC' }),
        );
    });

    it('shows a wall time’s clock in any zone, and how long ago it was in the panel’s', () => {
        const options = { dateStyle: 'medium', timeStyle: 'short', timeZone: 'UTC' } as const;
        const wall = formatDate('dateTime', '2026-03-04T09:30:00', { timeZone: 'Asia/Ho_Chi_Minh' });
        expect(wall?.text).toBe(new Date('2026-03-04T09:30:00Z').toLocaleString(undefined, options));
        expect(wall?.machine).toBe('2026-03-04T09:30:00');
        const now = Date.parse('2026-03-04T04:30:00Z');
        expect(formatDate('since', '2026-03-04T09:30:00', { timeZone: 'Asia/Ho_Chi_Minh', now })?.text).toBe(
            new Intl.RelativeTimeFormat(undefined, { numeric: 'auto' }).format(-2, 'hour'),
        );
    });

    it('writes the date and the time at the lengths it is given', () => {
        const date = formatDate('dateTime', '2026-03-04T20:00:00Z', {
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
        expect(formatDate('time', '2026-03-04T20:00:00Z', { timeZone: 'UTC', timeStyle: 'full' })?.text).toBe(
            new Date('2026-03-04T20:00:00Z').toLocaleString(undefined, { timeStyle: 'full', timeZone: 'UTC' }),
        );
    });

    it('formats nothing that isn’t a date', () => {
        expect(formatDate('dateTime', 'soon')).toBeNull();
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
