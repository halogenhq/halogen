import { describe, expect, it } from 'vitest';
import translations from '../lang/en.json';
import vietnamese from '../lang/vi.json';
import { wordsOf } from '../test/words';
import { directionOf, localeName, localeOf, translator } from './i18n';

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

describe('localeOf', () => {
    it("holds what the panel's words, numbers and dates are written in", () => {
        const panel = { locale: 'vi', catalogUrl: '', timezone: 'Asia/Ho_Chi_Minh', formattingLocale: 'vi-VN' };
        expect(localeOf(panel)).toEqual({
            t: expect.any(Function),
            language: 'vi',
            timeZone: 'Asia/Ho_Chi_Minh',
            formattingLocale: 'vi-VN',
            direction: 'ltr',
        });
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
        expect(t('activity.with_others', { label: 'Published', count: 1 })).toBe('Published with 1 other record');
        expect(t('activity.with_others', { label: 'Published', count: 3 })).toBe('Published with 3 other records');
        expect(t('table.pagination.range', { from: 1, to: 1, count: 1 })).toBe('1 to 1 of 1');
    });

    it('reads the Vietnamese catalog and uses its other form for every count', () => {
        const vi = wordsOf(vietnamese, 'vi');
        expect(vi('resources.created')).toBe('Đã tạo');
        expect(vi('imports.completed.body', { count: 1 })).toBe('Đã nhập 1 dòng.');
        expect(vi('imports.completed.body', { count: 3 })).toBe('Đã nhập 3 dòng.');
    });

    it("falls back to the plural's other form, and to the key", () => {
        const vi = wordsOf({ 'table.pagination.results.other': 'Hiển thị :count kết quả' }, 'vi');
        expect(vi('table.pagination.results', { count: 1 })).toBe('Hiển thị 1 kết quả');
        expect(vi('resources.created')).toBe('resources.created');
        expect(translator({})('actions.save')).toBe('actions.save');
    });
});
