import { describe, expect, it } from 'vitest';
import vectors from '../../../conformance/vectors/phone-numbers.json';
import { formatPhone, movePhone, phoneCountries, phoneUri, readPhone } from './phone';

type Case = { name: string; text: string; defaultCountry?: string; value: string; error?: string };

describe('readPhone', () => {
    it.each((vectors.cases as Case[]).filter(({ error }) => !error))('reads $name as the server does', (sent) => {
        expect(readPhone(sent.text, sent.defaultCountry ?? null).value).toBe(sent.value);
    });

    it('finds the country of a number that names its calling code', () => {
        expect(readPhone('+84 24 3826 0199', null).country).toBe('VN');
        expect(readPhone('+65 6521 1234', 'VN').country).toBe('SG');
        expect(readPhone('+1 604 555 0100', 'US').country).toBe('CA');
        expect(readPhone('+800 1234 5678', 'VN').country).toBeNull();
        expect(readPhone('0065 6521 1234', 'VN').country).toBe('SG');
    });

    it('finds it as soon as the calling code tells, and keeps the country chosen where several share one', () => {
        expect(readPhone('+8', 'VN').country).toBeNull();
        expect(readPhone('+84', null).country).toBe('VN');
        expect(readPhone('+1 6', 'CA').country).toBe('CA');
        expect(readPhone('+1 6', null).country).toBeNull();
    });

    it('keeps the country chosen for a national number, and a text that is no number as it is', () => {
        expect(readPhone('024 3826 0199', 'VN')).toEqual({ value: '+842438260199', country: 'VN' });
        expect(readPhone('024 3826 0199', null)).toEqual({ value: '024 3826 0199', country: null });
        expect(readPhone('call me', 'VN')).toEqual({ value: 'call me', country: 'VN' });
        expect(readPhone('', 'VN')).toEqual({ value: '', country: 'VN' });
    });

    it('keeps an extension for the server to refuse', () => {
        expect(readPhone('(415) 555-2671 x5', 'US').value).toBe('+14155552671 ext. 5');
    });
});

describe('formatPhone', () => {
    it('writes a number in either format', () => {
        expect(formatPhone('+842438260199', undefined)).toBe('+84 24 3826 0199');
        expect(formatPhone('+842438260199', 'national')).toBe('024 3826 0199');
        expect(formatPhone('+80012345678', 'national')).toBe('+800 1234 5678');
        expect(formatPhone('024 3826 0199', 'international', 'VN')).toBe('+84 24 3826 0199');
    });

    it('gives nothing for a text that is no number', () => {
        for (const text of ['', 'call me', '+84 1', '024 3826 0199']) expect(formatPhone(text, undefined)).toBeNull();
    });
});

describe('movePhone', () => {
    it('gives the digits after the calling code to the country that the user picks', () => {
        expect(movePhone('+1 415 555 2671', 'CA')).toBe('+14155552671');
        expect(movePhone('+84 24 38', 'SG')).toBe('+652438');
        expect(movePhone('+84', 'SG')).toBe('');
    });

    it('keeps a national number as the user typed it', () => {
        for (const text of ['', '024 3826 0199', 'call me']) expect(movePhone(text, 'SG')).toBe(text);
    });
});

describe('phoneUri', () => {
    it('links a number, with its extension', () => {
        expect(phoneUri('+842438260199')).toBe('tel:+842438260199');
        expect(phoneUri('+1 (415) 555-2671 ext. 5')).toBe('tel:+14155552671;ext=5');
    });
});

describe('phoneCountries', () => {
    it("offers the host's countries in their order", () => {
        expect(phoneCountries(['VN', 'SG'], 'vi')).toEqual([
            { code: 'VN', name: 'Việt Nam', callingCode: '+84' },
            { code: 'SG', name: 'Singapore', callingCode: '+65' },
        ]);
    });

    it('offers every country with a calling code by its name', () => {
        const names = phoneCountries(undefined, 'en').map(({ name }) => name);
        expect(names.length).toBeGreaterThan(200);
        expect(names[0]).toBe('Afghanistan');
        expect(names).toEqual([...names].sort(new Intl.Collator('en').compare));
    });
});
