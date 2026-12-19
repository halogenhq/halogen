import { describe, expect, it } from 'vitest';
import { fieldWidth, modalWidth } from './width';

describe('fieldWidth', () => {
    it('narrows an amount of money, a number and a short code to their tokens', () => {
        expect(fieldWidth({ currency: 'VND', type: 'number' })).toBe('max-w-field-money');
        expect(fieldWidth({ mask: { money: { decimal: '.', thousands: ',', precision: 2 } } })).toBe(
            'max-w-field-money',
        );
        expect(fieldWidth({ type: 'number', suffix: 'min' })).toBe('max-w-field-number');
        expect(fieldWidth({ maxLength: 2 })).toBe('max-w-field-code');
        expect(fieldWidth({ maxLength: 8 })).toBe('max-w-field-code');
    });

    it('lets other text span its column', () => {
        expect(fieldWidth({})).toBeUndefined();
        expect(fieldWidth({ maxLength: 9 })).toBeUndefined();
        expect(fieldWidth({ maxLength: 6, type: 'password' })).toBeUndefined();
        expect(fieldWidth({ maxLength: 6, mask: { pattern: '99-99' } })).toBeUndefined();
        expect(fieldWidth({ maxLength: 6, prefix: '#' })).toBeUndefined();
    });
});

describe('modalWidth', () => {
    it("overrides the modal's own width from the `sm` breakpoint up", () => {
        expect(modalWidth('2xl', 'lg')).toBe('sm:max-w-2xl!');
        expect(modalWidth('full', 'lg')).toBe('sm:max-w-full-inset!');
    });

    it('takes the fallback when the schema sets none', () => {
        expect(modalWidth(undefined, 'lg')).toBe('sm:max-w-lg!');
        expect(modalWidth(null, 'md')).toBe('sm:max-w-md!');
    });
});
