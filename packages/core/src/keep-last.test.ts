import { describe, expect, it, vi } from 'vitest';
import { keepLast } from './keep-last';

describe('keepLast', () => {
    it('computes again once an argument is another value', () => {
        const compute = vi.fn((list: string[], suffix: string) => list.map((item) => item + suffix));
        const last = keepLast(compute);
        const list = ['a', 'b'];
        const first = last(list, '!');
        expect(first).toEqual(['a!', 'b!']);
        expect(last(list, '!')).toBe(first);
        expect(last(list, '?')).toEqual(['a?', 'b?']);
        expect(last(['a', 'b'], '?')).toEqual(['a?', 'b?']);
        expect(compute).toHaveBeenCalledTimes(3);
    });
});
