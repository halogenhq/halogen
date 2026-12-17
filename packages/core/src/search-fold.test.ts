import { describe, expect, it } from 'vitest';
import { foldSearch, startsWords } from './search-fold';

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

describe('startsWords', () => {
    it('matches when each word of the query starts a word of the text', () => {
        expect(startsWords('New post', 'new po')).toBe(true);
        expect(startsWords('Create post', 'post create')).toBe(true);
        expect(startsWords('Bài viết lưu trữ', 'bai luu')).toBe(true);
        expect(startsWords('Search Console', 'console')).toBe(true);
    });

    it('leaves out letters that only follow each other apart', () => {
        expect(startsWords('Create comment', 'react')).toBe(false);
        expect(startsWords('Posts', 'osts')).toBe(false);
        expect(startsWords('Create post', 'posts')).toBe(false);
    });
});
