import { describe, expect, it } from 'vitest';
import { fieldWidth } from './width';

describe('fieldWidth', () => {
    it('narrows an amount of money, a number and a short code to their tokens', () => {
        expect(fieldWidth({ currency: 'VND', type: 'number' })).toBe('max-w-field-money');
        expect(fieldWidth({ mask: { money: { decimal: '.', thousands: ',', precision: 2 } } })).toBe(
            'max-w-field-money',
        );
        expect(fieldWidth({ type: 'number', suffix: 'min' })).toBe('max-w-field-number');
        expect(fieldWidth({ type: 'number', placeholder: 'Unlimited' })).toBe('max-w-field-number');
        expect(fieldWidth({ maxLength: 2 })).toBe('max-w-field-code');
        expect(fieldWidth({ maxLength: 8 })).toBe('max-w-field-code');
    });

    it('widens a number for a placeholder that its width would cut', () => {
        expect(fieldWidth({ type: 'number', placeholder: 'Không giới hạn' })).toBe('max-w-field-money');
    });

    it('lets other text span its column', () => {
        expect(fieldWidth({})).toBeUndefined();
        expect(fieldWidth({ maxLength: 9 })).toBeUndefined();
        expect(fieldWidth({ maxLength: 6, type: 'password' })).toBeUndefined();
        expect(fieldWidth({ maxLength: 6, mask: { pattern: '99-99' } })).toBeUndefined();
        expect(fieldWidth({ maxLength: 6, prefix: '#' })).toBeUndefined();
    });
});
