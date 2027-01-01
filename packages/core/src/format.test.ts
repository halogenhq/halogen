import { describe, expect, it } from 'vitest';
import type { NumberFormat } from './contract.gen';
import codes from '../../../conformance/vectors/codes.json';
import { formatKilobytes, formatNumber, limitWords, MINOR_UNITS, splitList } from './format';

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

    it("divides an amount in minor units by its own currency's, as ISO 4217 has it", () => {
        expect(MINOR_UNITS).toEqual(codes.minorUnits);
        const shown = (value: unknown, currency?: string, more: NumberFormat = {}) =>
            formatNumber(value, { locale: 'en-US', minorUnits: true, currency, ...more })?.replace('\u00a0', ' ');
        expect(shown(500, 'USD')).toBe('$5.00');
        expect(shown(500, 'JPY')).toBe('¥500');
        expect(shown(1250, 'KWD')).toBe('KWD 1.250');
        expect(shown(1234567, 'IDR'), 'of which Intl shows no digits').toBe('IDR 12,345.67');
        expect(shown('12345678901234567', 'EUR')).toBe('€123,456,789,012,345.67');
        expect(shown(129900, 'USD', { decimalPlaces: 0 })).toBe('$1,299');
        expect(shown(129900000, 'USD', { compact: true })).toBe('$1.3M');
        expect(shown(500), 'without a currency').toBe('500');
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

    it('writes what rounds to zero without a sign', () => {
        const shown = (value: unknown, format: NumberFormat = {}) =>
            formatNumber(value, { locale: 'en-US', ...format });
        expect(shown(-0)).toBe('0');
        expect(shown('-0.00', { currency: 'USD' })).toBe('$0.00');
        expect(shown(-0.004, { decimalPlaces: 2 })).toBe('0.00');
        expect(shown(-0.006, { decimalPlaces: 2 })).toBe('-0.01');
    });

    it('formats nothing that isn’t a number', () => {
        for (const value of ['', ' ', 'abc', null, undefined, true, [1], Number.NaN]) {
            expect(formatNumber(value, { locale: 'en' })).toBeNull();
        }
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
