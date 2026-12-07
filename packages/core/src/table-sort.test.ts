import { describe, expect, it } from 'vitest';
import { levelParam, MAX_SORT_LEVELS, sortLevels, sortParam } from './table-sort';

describe('table sort', () => {
    it('writes each level in turn, a descending one after a dash', () => {
        expect(levelParam({ name: 'stage', descending: false })).toBe('stage');
        expect(levelParam({ name: 'stage', descending: true })).toBe('-stage');
        expect(
            sortParam([
                { name: 'published_at', descending: true },
                { name: 'title', descending: false },
            ]),
        ).toBe('-published_at,title');
    });

    it('writes no sort without a level, and no more levels than the server keeps', () => {
        expect(sortParam([])).toBeUndefined();
        const levels = Array.from({ length: MAX_SORT_LEVELS + 2 }, (_, index) => ({
            name: `c${index}`,
            descending: false,
        }));
        expect(sortParam(levels)?.split(',')).toHaveLength(MAX_SORT_LEVELS);
    });

    it('reads the levels back from what it writes', () => {
        const levels = [
            { name: 'published_at', descending: true },
            { name: 'title', descending: false },
        ];
        expect(sortLevels(sortParam(levels))).toEqual(levels);
        expect(sortLevels(undefined)).toEqual([]);
    });
});
