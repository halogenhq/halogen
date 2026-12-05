import { describe, expect, it } from 'vitest';
import { formatDate, formatNumber } from '@/lib/format';

const number = (value: number, options: Intl.NumberFormatOptions) =>
    new Intl.NumberFormat(undefined, options).format(value);

describe('formatNumber', () => {
    it('shows a number with its decimal places', () => {
        expect(formatNumber(1234.5, { decimalPlaces: 2 })).toBe(
            number(1234.5, { minimumFractionDigits: 2, maximumFractionDigits: 2 }),
        );
        expect(formatNumber(1234.5, {})).toBe(number(1234.5, {}));
    });

    it('shows money in its currency, with the currency’s decimal places unless told otherwise', () => {
        expect(formatNumber(1234.5, { currency: 'EUR' })).toBe(number(1234.5, { style: 'currency', currency: 'EUR' }));
        expect(formatNumber('1234.5', { currency: 'JPY' })).toBe(
            number(1234.5, { style: 'currency', currency: 'JPY' }),
        );
        expect(formatNumber(3, { currency: 'USD', decimalPlaces: 0 })).toBe(
            number(3, { style: 'currency', currency: 'USD', maximumFractionDigits: 0 }),
        );
    });

    it('shows a decimal’s every digit, past what a number keeps', () => {
        const options = { minimumFractionDigits: 2, maximumFractionDigits: 2 };
        expect(formatNumber('12345678901234567.89', { decimalPlaces: 2 })).toBe(
            new Intl.NumberFormat(undefined, options).format('12345678901234567.89'),
        );
        expect(formatNumber('12345678901234567.89', { decimalPlaces: 2 })).not.toBe(
            number(Number('12345678901234567.89'), options),
        );
    });

    it('formats nothing that isn’t a number', () => {
        for (const value of ['', ' ', 'abc', null, undefined, true, [1], Number.NaN]) {
            expect(formatNumber(value, {})).toBeNull();
        }
    });
});

describe('formatDate', () => {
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

    it('formats nothing that isn’t a date', () => {
        expect(formatDate('dateTime', 'soon')).toBeNull();
    });
});
