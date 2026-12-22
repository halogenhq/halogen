import { describe, expect, it } from 'vitest';
import { sparkline } from './sparkline';

describe('sparkline', () => {
    it('reads the lowest, the highest and the last of its values', () => {
        expect(sparkline([2, 0, 5, 3])).toEqual({ points: [2, 0, 5, 3], min: 0, max: 5, last: 3 });
    });

    it('has no line without a number', () => {
        for (const value of [null, undefined, [], '3', [null]]) expect(sparkline(value)).toBeNull();
    });
});
