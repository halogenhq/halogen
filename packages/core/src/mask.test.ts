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

    it('writes the number that the typed text reads', () => {
        expect(parseMoney('1,250,000', dong)).toBe(1250000);
        expect(parseMoney('1.234,50', euro)).toBe(1234.5);
        expect(parseMoney('  ', dong)).toBeNull();
        expect(parseMoney('12a', dong)).toBe('12a');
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
