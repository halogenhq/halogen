import { describe, expect, it } from 'vitest';
import type { NumberFormat } from './contract.gen';
import { formatDate, formatKilobytes, formatNumber, limitWords, splitList } from './format';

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

    it('writes a time of day as the locale writes a time, with its seconds only at a longer style, in any zone', () => {
        const options = { format: 'time', timeZone: 'Asia/Ho_Chi_Minh' } as const;
        expect(formatDate('18:30:00', { ...options, locale: 'en' })).toEqual({
            text: '6:30 PM',
            machine: '18:30:00',
            full: '6:30 PM',
        });
        expect(formatDate('18:30:00', { ...options, locale: 'vi' })?.text).toBe('18:30');
        expect(formatDate('18:30', { ...options, locale: 'en' })?.text).toBe('6:30 PM');
        expect(formatDate('18:30:15', { ...options, locale: 'en', timeStyle: 'medium' })?.text).toBe('6:30:15 PM');
        expect(formatDate('18:30:15', { ...options, locale: 'en', timeStyle: 'full' })?.text, 'no zone to name').toBe(
            '6:30:15 PM',
        );
        expect(formatDate('18:30:00', { format: 'since', locale: 'en' })?.text).toBe('6:30 PM');
        expect(formatDate('25:00', options)).toBeNull();
    });

    it('formats nothing that isn’t a date', () => {
        expect(formatDate('soon', { format: 'dateTime' })).toBeNull();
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

describe('formatKilobytes', () => {
    it('writes a size in kilobytes, or in megabytes from 1024 up, as the locale does', () => {
        expect(formatKilobytes(512, 'en')).toBe('512 kB');
        expect(formatKilobytes(2048, 'en')).toBe('2 MB');
        expect(formatKilobytes(1536, 'en')).toBe('1.5 MB');
        expect(formatKilobytes(1536, 'vi')).toBe('1,5 MB');
    });
});
