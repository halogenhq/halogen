import { describe, expect, it } from 'vitest';
import { currencyAffix, numberInputText, readNumber } from './number-input';

describe('number inputs', () => {
    it.each([
        ['', null],
        [' 12 ', 12],
        ['-1.25', -1.25],
        ['1e3', 1000],
        ['abc', 'abc'],
        ['\ufeff', '\ufeff'],
        ['9007199254740993', '9007199254740993'],
        ['123456789012345.68', '123456789012345.68'],
    ])('reads the stored number %j without a locale', (text, expected) => {
        expect(readNumber(text)).toEqual(expected);
    });

    it('read the locale’s decimal and grouping separators, and an amount’s symbol', () => {
        expect(readNumber('2.500.000', 'vi', 'VND')).toBe(2500000);
        expect(readNumber('2.500.000 ₫', 'vi', 'VND')).toBe(2500000);
        expect(readNumber('₫2,500,000', 'en', 'VND')).toBe(2500000);
        expect(readNumber('1,5', 'vi')).toBe(1.5);
        expect(readNumber('1,234.5', 'en')).toBe(1234.5);
        expect(readNumber('-3', 'en')).toBe(-3);
    });

    it('keeps exact digits when the locale reads a large integer or decimal', () => {
        expect(readNumber('9007199254740993', 'en')).toBe('9007199254740993');
        expect(readNumber('9,007,199,254,740,993', 'en')).toBe('9007199254740993');
        expect(readNumber('9.007.199.254.740.993', 'vi')).toBe('9007199254740993');
        expect(readNumber('-9.223.372.036.854.775.808', 'vi')).toBe('-9223372036854775808');
        expect(readNumber('18.446.744.073.709.551.615 ₫', 'vi', 'VND')).toBe('18446744073709551615');
        expect(readNumber('9.007.199.254.740.993,00', 'vi')).toBe('9007199254740993');
        expect(readNumber('٩٠٠٧١٩٩٢٥٤٧٤٠٩٩٣', 'ar-EG')).toBe('9007199254740993');
        expect(readNumber('99.999.999.999.999,99', 'vi')).toBe('99999999999999.99');
        expect(readNumber('9007199254740991', 'en'), 'a safe integer stays a number').toBe(9007199254740991);
    });

    it('write nothing for an empty input, and the text itself when the locale can’t read it, never a zero', () => {
        expect(readNumber('  ', 'vi')).toBeNull();
        expect(readNumber('\u0085', 'vi')).toBeNull();
        expect(readNumber('\ufeff', 'vi')).toBe('\ufeff');
        expect(readNumber('abc', 'vi', 'VND')).toBe('abc');
        expect(readNumber('2.500.000', 'en')).toBe('2.500.000');
    });

    it('show an amount grouped at its currency’s places, and any other number as it is typed', () => {
        expect(numberInputText(2500000, 'vi', 'VND')).toBe('2.500.000');
        expect(numberInputText(2500000, 'en', 'VND')).toBe('2,500,000');
        expect(numberInputText(1234.5, 'de', 'EUR')).toBe('1.234,50');
        expect(numberInputText(2026, 'en')).toBe('2026');
        expect(numberInputText(1.5, 'vi')).toBe('1,5');
        expect(numberInputText('12345678901234567.89', 'en'), 'a decimal keeps its digits').toBe(
            '12345678901234567.89',
        );
        expect(numberInputText(null, 'en')).toBe('');
        expect(numberInputText('\u00851.5\u0085', 'en')).toBe('1.5');
        expect(numberInputText('\ufeff1.5', 'en')).toBe('\ufeff1.5');
        expect(numberInputText('abc', 'en')).toBe('abc');
    });

    it('put the currency’s symbol where the locale writes it', () => {
        expect(currencyAffix('vi', 'VND')).toEqual({ symbol: '₫', side: 'end' });
        expect(currencyAffix('en', 'VND')).toEqual({ symbol: '₫', side: 'start' });
    });
});
