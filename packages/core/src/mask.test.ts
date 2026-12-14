import { describe, expect, it } from 'vitest';
import { formatMoney, formatPattern, parseMoney } from './mask';

const dong = { thousands: ',', decimal: '.', precision: 0 };
const euro = { thousands: '.', decimal: ',', precision: 2 };

describe('money masks', () => {
    it('groups the thousands at the precision of the mask', () => {
        expect(formatMoney(1250000, dong)).toBe('1,250,000');
        expect(formatMoney(1234.5, euro)).toBe('1.234,50');
        expect(formatMoney(-999, dong)).toBe('-999');
        expect(formatMoney(null, dong)).toBe('');
        expect(formatMoney('abc', dong)).toBe('abc');
    });

    it('keeps every digit of large integers and decimal amounts in both directions', () => {
        expect(parseMoney('9,007,199,254,740,993', dong)).toBe('9007199254740993');
        expect(formatMoney('9007199254740993', dong)).toBe('9,007,199,254,740,993');
        expect(parseMoney('-99.999.999.999.999,99', euro)).toBe('-99999999999999.99');
        expect(formatMoney('-99999999999999.99', euro)).toBe('-99.999.999.999.999,99');
        expect(formatMoney('99999999999999.995', euro)).toBe('100.000.000.000.000,00');
        expect(formatMoney('-0.005', euro)).toBe('-0,01');
        expect(formatMoney(parseMoney('0,0000001', euro), euro)).toBe('0,00');
        expect(formatMoney(1e-7, { ...euro, precision: 7 })).toBe('0,0000001');
    });

    it('writes the number that the typed text reads', () => {
        expect(parseMoney('1,250,000', dong)).toBe(1250000);
        expect(parseMoney('1.234,50', euro)).toBe(1234.5);
        expect(parseMoney('  ', dong)).toBeNull();
        expect(parseMoney('\u0085', dong)).toBeNull();
        expect(parseMoney('\ufeff', dong)).toBe('\ufeff');
        expect(parseMoney('12a', dong)).toBe('12a');
        expect(parseMoney('1.2,3,4', euro)).toBe('1.2,3,4');
        expect(parseMoney('9.007.199.254.740.993,00', euro)).toBe('9007199254740993');
    });
});

describe('pattern masks', () => {
    it('types the pattern for the user and drops what a place does not take', () => {
        expect(formatPattern('12ab', '99-aa')).toBe('12-ab');
        expect(formatPattern('12-ab', '99-aa')).toBe('12-ab');
        expect(formatPattern('1x2', '99-aa')).toBe('12');
        expect(formatPattern('12abcd', '99-aa')).toBe('12-ab');
        expect(formatPattern('A1b2', '**-**')).toBe('A1-b2');
    });
});
