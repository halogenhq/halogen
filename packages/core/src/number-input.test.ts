import { describe, expect, it } from 'vitest';
import type { TextInput } from './contract.gen';
import vector from '../../../conformance/vectors/minor-amounts.json';
import {
    amountInputMode,
    amountOf,
    currencyAffix,
    numberInputText,
    readNumber,
    steppedText,
    stepOf,
} from './number-input';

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
        expect(readNumber('2.500.000', 'vi', { currency: 'VND' })).toBe(2500000);
        expect(readNumber('2.500.000 ₫', 'vi', { currency: 'VND' })).toBe(2500000);
        expect(readNumber('₫2,500,000', 'en', { currency: 'VND' })).toBe(2500000);
        expect(readNumber('1,5', 'vi')).toBe(1.5);
        expect(readNumber('1,234.5', 'en')).toBe(1234.5);
        expect(readNumber('-3', 'en')).toBe(-3);
    });

    it('keeps exact digits when the locale reads a large integer or decimal', () => {
        expect(readNumber('9007199254740993', 'en')).toBe('9007199254740993');
        expect(readNumber('9,007,199,254,740,993', 'en')).toBe('9007199254740993');
        expect(readNumber('9.007.199.254.740.993', 'vi')).toBe('9007199254740993');
        expect(readNumber('-9.223.372.036.854.775.808', 'vi')).toBe('-9223372036854775808');
        expect(readNumber('18.446.744.073.709.551.615 ₫', 'vi', { currency: 'VND' })).toBe('18446744073709551615');
        expect(readNumber('9.007.199.254.740.993,00', 'vi')).toBe('9007199254740993');
        expect(readNumber('٩٠٠٧١٩٩٢٥٤٧٤٠٩٩٣', 'ar-EG')).toBe('9007199254740993');
        expect(readNumber('99.999.999.999.999,99', 'vi')).toBe('99999999999999.99');
        expect(readNumber('9007199254740991', 'en'), 'a safe integer stays a number').toBe(9007199254740991);
    });

    it('write nothing for an empty input, and the text itself when the locale can’t read it, never a zero', () => {
        expect(readNumber('  ', 'vi')).toBeNull();
        expect(readNumber('\u0085', 'vi')).toBeNull();
        expect(readNumber('\ufeff', 'vi')).toBe('\ufeff');
        expect(readNumber('abc', 'vi', { currency: 'VND' })).toBe('abc');
        expect(readNumber('2.500.000', 'en')).toBe('2.500.000');
    });

    it.each([
        ['1,5', 'ArrowUp', 0.5, '2'],
        ['', 'ArrowDown', 1, '-1'],
        ['2', 'PageUp', 0.25, '4,5'],
        ['1.5x', 'ArrowUp', 1, '1.5x'],
        ['9007199254740993', 'ArrowUp', 1, '9007199254740993'],
        ['2', 'Home', 1, null],
    ])('steps %j on %s by %d in the locale', (text, key, step, shown) => {
        expect(steppedText(text, { key }, 'vi', step)).toBe(shown);
    });

    it('show an amount grouped at its currency’s places, and any other number as it is typed', () => {
        expect(numberInputText(2500000, 'vi', { currency: 'VND' })).toBe('2.500.000');
        expect(numberInputText(2500000, 'en', { currency: 'VND' })).toBe('2,500,000');
        expect(numberInputText(1234.5, 'de', { currency: 'EUR' })).toBe('1.234,50');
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

    it.each(vector.cases)('show $value in the minor unit of $currency as $amount, and read it back', (shared) => {
        const { currency, value, amount } = shared;
        const input = { currency, minorUnits: true };
        const shown = numberInputText(value, 'en', input);
        expect(shown.replaceAll(',', '')).toBe(amount);
        expect(readNumber(shown, 'en', input)).toBe(value);
        expect(readNumber(numberInputText(value, 'vi', input), 'vi', input)).toBe(value);
        expect(String(amountOf(String(value), input))).toBe(amount);
        expect(amountOf(value, input)).toBe(typeof value === 'number' ? Number(amount) : amount);
    });

    it('read an amount to a whole minor unit without a float’s error, whatever its separators', () => {
        const read = (text: string, currency: string, mask?: TextInput['mask']) =>
            readNumber(text, 'en', { currency, minorUnits: true, mask });
        expect(read('$1,234.5', 'USD')).toBe(123450);
        expect(read('1.15', 'USD')).toBe(115);
        expect(read('19.999', 'USD')).toBe(2000);
        expect(read('-0.004', 'USD')).toBe(0);
        expect(read('0.0000001', 'USD')).toBe(0);
        expect(read('1250.5', 'JPY')).toBe(1251);
        expect(read('1.2345', 'KWD')).toBe(1235);
        expect(read('12,345.67', 'IDR'), 'of which Intl shows no digits').toBe(1234567);
        expect(read('', 'USD')).toBeNull();
        expect(read('abc', 'USD')).toBe('abc');
        const euro = { money: { thousands: '.', decimal: ',', precision: 2 } };
        expect(read('1.234,50', 'EUR', euro)).toBe(123450);
        expect(numberInputText(123450, 'en', { currency: 'EUR', minorUnits: true, mask: euro })).toBe('1.234,50');
    });

    it('ask for a keyboard with a decimal point where the amount has digits after it, whatever the column holds', () => {
        expect(amountInputMode({ currency: 'USD', minorUnits: true })).toBe('decimal');
        expect(amountInputMode({ currency: 'JPY', minorUnits: true })).toBe('numeric');
        expect(amountInputMode({ currency: 'USD' })).toBeUndefined();
    });

    it('step an amount by one of its currency, unless the field says otherwise', () => {
        expect(stepOf({ currency: 'USD', minorUnits: true })).toBe(100);
        expect(stepOf({ currency: 'JPY', minorUnits: true })).toBe(1);
        expect(stepOf({ currency: 'KWD', minorUnits: true })).toBe(1000);
        expect(stepOf({ currency: 'USD', minorUnits: true, step: 25 })).toBe(25);
        expect(stepOf({ currency: 'USD' })).toBe(1);
    });

    it('put the currency’s symbol where the locale writes it', () => {
        expect(currencyAffix('vi', 'VND')).toEqual({ symbol: '₫', side: 'end' });
        expect(currencyAffix('en', 'VND')).toEqual({ symbol: '₫', side: 'start' });
    });
});
