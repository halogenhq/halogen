import { describe, expect, it } from 'vitest';
import translations from '../lang/en.json';
import { wordsOf } from '../test/words';
import { directionOf, localeName, translator } from './i18n';

describe('localeName', () => {
    it('names each language in its own words', () => {
        expect(localeName('vi')).toBe('Tiếng Việt');
        expect(localeName('en')).toBe('English');
        expect(localeName('fr')).toBe('Français');
    });
});

describe('directionOf', () => {
    it('is right to left when the catalog says so alone', () => {
        expect(directionOf(wordsOf({ 'layout.direction': 'rtl' }, 'ar'))).toBe('rtl');
        expect(directionOf(wordsOf(translations))).toBe('ltr');
        expect(directionOf(translator({}))).toBe('ltr');
    });
});

describe('translator', () => {
    const t = wordsOf(translations);

    it('replaces placeholders in one pass, leaving unknown ones', () => {
        expect(t('table.pagination.page', { page: 2, pages: 10 })).toBe('Page 2 of 10');
        expect(t('table.filters.indicator', { label: 'Status', value: ':label' })).toBe('Status: :label');
        expect(t('table.copy')).toBe('Copy :label');
    });

    it("picks a plural message's form by the count's category in the locale", () => {
        expect(t('table.pagination.results', { count: 1 })).toBe('Showing 1 result');
        expect(t('table.pagination.results', { count: 3 })).toBe('Showing 3 results');
        expect(t('table.pagination.range', { from: 1, to: 1, count: 1 })).toBe('Showing 1 to 1 of 1 result');
    });

    it("falls back to the plural's other form, and to the key", () => {
        const vi = wordsOf({ 'table.pagination.results.other': 'Hiển thị :count kết quả' }, 'vi');
        expect(vi('table.pagination.results', { count: 1 })).toBe('Hiển thị 1 kết quả');
        expect(vi('resources.created')).toBe('resources.created');
        expect(translator({})('actions.save')).toBe('actions.save');
    });
});
