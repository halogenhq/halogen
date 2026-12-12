import { describe, expect, it } from 'vitest';
import { foldSearch } from './search-fold';

describe('foldSearch', () => {
    it('reads a text the same whatever its case and accents', () => {
        expect(foldSearch('Hà Nội')).toBe(foldSearch('ha noi'));
        expect(foldSearch('Đà Nẵng')).toBe('da nang');
        expect(foldSearch('Crème Brûlée')).toBe('creme brulee');
    });

    it('keeps the spaces and letters that carry no accent', () => {
        expect(foldSearch('The Forge Loft')).toBe('the forge loft');
    });
});
