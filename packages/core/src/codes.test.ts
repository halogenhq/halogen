import { describe, expect, it } from 'vitest';
import vectors from '../../../conformance/vectors/codes.json';
import { codeName, codeOptions } from './codes';

describe('codeName', () => {
    it("names a code in the viewer's language", () => {
        expect(codeName('country', 'VN', 'en')).toBe('Vietnam');
        expect(codeName('country', 'VN', 'vi')).toBe('Việt Nam');
        expect(codeName('language', 'vi', 'vi')).toBe('Tiếng Việt');
        expect(codeName('language', 'vi', 'fr')).toBe('Vietnamien');
        expect(codeName('currency', 'VND', 'en')).toBe('Vietnamese Dong (VND)');
        expect(codeName('timeZone', 'Asia/Ho_Chi_Minh', 'en')).toBe('Asia/Ho Chi Minh (GMT+7)');
    });

    it('shows a code that the engine has no name of, and a value that is no code, as it is', () => {
        expect(codeName('country', 'XQ', 'en')).toBe('XQ');
        expect(codeName('country', 'Vietnam', 'en')).toBe('Vietnam');
        expect(codeName('currency', '', 'en')).toBe('');
        expect(codeName('language', 'not a tag', 'en')).toBe('not a tag');
        expect(codeName('timeZone', 'Mars/Olympus', 'en')).toBe('Mars/Olympus');
    });

    it('tells a code apart from another of one name by its code', () => {
        expect(codeName('language', 'tw', 'en')).toBe('Akan');
        expect(codeName('language', 'tw', 'vi', ['ak', 'en', 'tw'])).toBe('Tiếng Akan (tw)');
        expect(codeName('language', 'ak', 'en', ['en', 'tw'])).toBe('Akan (ak)');
        expect(codeName('language', 'en', 'en', ['ak', 'en', 'tw'])).toBe('English');
    });

    it("gives every country and every time zone a name or an offset, a zone's former name included", () => {
        expect(vectors.countries.filter((code) => codeName('country', code, 'vi') === code)).toEqual([]);
        const zones = [...vectors.timeZones, ...vectors.timeZoneLinks];
        expect(zones.filter((zone) => !/\(GMT/.test(codeName('timeZone', zone, 'en')))).toEqual([]);
    });
});

describe('codeOptions', () => {
    it("puts the preferred codes first, in the host's order, and sorts the others by name", () => {
        const source = { kind: 'country' as const, codes: ['DE', 'AT', 'VN', 'SG', 'SE'], preferred: ['VN', 'SG'] };
        expect(codeOptions(source, 'en')).toEqual({
            preferred: [
                { value: 'VN', label: 'Vietnam' },
                { value: 'SG', label: 'Singapore' },
            ],
            others: [
                { value: 'AT', label: 'Austria' },
                { value: 'DE', label: 'Germany' },
                { value: 'SE', label: 'Sweden' },
            ],
        });
        const swedish = codeOptions({ kind: 'country', codes: ['AT', 'EG', 'SE'] }, 'sv').others;
        expect(swedish.map(({ label }) => label)).toEqual(['Egypten', 'Sverige', 'Österrike']);
    });

    it('gives no two codes one name', () => {
        for (const kind of ['country', 'currency', 'language'] as const) {
            const codes = { country: vectors.countries, currency: vectors.currencies, language: vectors.languages }[
                kind
            ];
            for (const locale of ['en', 'vi']) {
                const { preferred, others } = codeOptions({ kind, codes, preferred: codes.slice(0, 9) }, locale);
                const labels = [...preferred, ...others].map(({ label }) => label);
                expect(new Set(labels).size, `${kind} in ${locale}`).toBe(codes.length);
            }
        }
        const { preferred, others } = codeOptions({ kind: 'language', codes: ['ak', 'tw'], preferred: ['tw'] }, 'en');
        expect([...preferred, ...others].map(({ label }) => label)).toEqual(['Akan (tw)', 'Akan (ak)']);
    });

    it('puts a code without a name last', () => {
        const { others } = codeOptions({ kind: 'country', codes: ['XQ', 'VN'] }, 'en');
        expect(others.map(({ value }) => value)).toEqual(['VN', 'XQ']);
    });
});
