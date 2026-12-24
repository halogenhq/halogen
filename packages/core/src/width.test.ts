import { describe, expect, it } from 'vitest';
import { fieldWidth } from './width';

describe('fieldWidth', () => {
    it('narrows an amount of money, a number and a short code to their tokens', () => {
        expect(fieldWidth({ currency: 'VND', type: 'number' })).toBe('max-w-52');
        expect(fieldWidth({ mask: { money: { decimal: '.', thousands: ',', precision: 2 } } })).toBe('max-w-52');
        expect(fieldWidth({ type: 'number', suffix: 'min' })).toBe('max-w-32');
        expect(fieldWidth({ type: 'number', placeholder: 'Unlimited' })).toBe('max-w-32');
        expect(fieldWidth({ maxLength: 2 })).toBe('max-w-32');
        expect(fieldWidth({ maxLength: 8 })).toBe('max-w-32');
    });

    it('widens a number for a placeholder that its width would cut', () => {
        expect(fieldWidth({ type: 'number', placeholder: 'Không giới hạn' })).toBe('max-w-52');
    });

    it('lets other text span its column', () => {
        expect(fieldWidth({})).toBeUndefined();
        expect(fieldWidth({ maxLength: 9 })).toBeUndefined();
        expect(fieldWidth({ maxLength: 6, type: 'password' })).toBeUndefined();
        expect(fieldWidth({ maxLength: 6, mask: { pattern: '99-99' } })).toBeUndefined();
        expect(fieldWidth({ maxLength: 6, prefix: '#' })).toBeUndefined();
    });
});
