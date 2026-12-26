import { describe, expect, it } from 'vitest';
import type { FormField } from './components';
import type { Component, FormLocales } from './contract.gen';
import { addressInLocale, fallbackLocale } from './content-locales';
import type { FieldState } from './expr';
import { localeMarks, requiredLocales, startingLocale } from './form-locales';
import { createFormSession } from './form-session';
import { translator } from './i18n';

const locales: FormLocales = {
    available: [
        { code: 'en', label: 'English' },
        { code: 'vi', label: 'Vietnamese' },
    ],
    active: 'en',
};

const title = {
    component: 'TextInput',
    name: 'title',
    label: 'Title',
    required: true,
    translatable: true,
} as unknown as Component;

// Shows while the title reads Meetup.
const status = {
    component: 'TextInput',
    name: 'status',
    label: 'Status',
    required: false,
    visibleWhen: { op: 'eq', field: 'title', value: 'Meetup' },
} as unknown as Component;

function session(record?: Record<string, unknown>) {
    return createFormSession({
        components: [title, status],
        operation: record ? 'edit' : 'create',
        record,
        locales,
        t: translator({}),
        notify: () => {},
    });
}

describe('startingLocale', () => {
    it('opens in the locale that the address names, else in the one the server chose', () => {
        expect(startingLocale(locales, 'https://example.test/admin/meetups/1/edit?locale=vi')).toBe('vi');
        expect(startingLocale(locales, 'https://example.test/admin/meetups/1/edit?locale=VI')).toBe('vi');
        expect(startingLocale(locales, 'https://example.test/admin/meetups/1/edit?locale=fr')).toBe('en');
        expect(startingLocale(locales, 'https://example.test/admin/meetups/1/edit')).toBe('en');
        expect(startingLocale(undefined, 'https://example.test/')).toBeNull();
    });
});

describe('a translatable field', () => {
    it('shows the active locale, and a switch keeps what each locale holds', () => {
        const form = session({ title: { en: 'Meetup', vi: 'Gặp mặt', fr: 'Rencontre' } });
        expect(form.getField('title').value).toBe('Meetup');
        form.setValue('title', 'Meetups');
        form.setLocale('vi');
        expect(form.getField('title').value).toBe('Gặp mặt');
        form.setValue('title', 'Buổi gặp mặt');
        expect(form.getSnapshot().values.title).toEqual({ en: 'Meetups', vi: 'Buổi gặp mặt', fr: 'Rencontre' });
        form.setLocale('en');
        expect(form.getField('title').value).toBe('Meetups');
    });

    it("shows an empty text in a locale that its map lacks, and refuses a locale the form doesn't offer", () => {
        const form = session();
        expect(form.getSnapshot().values.title).toEqual({});
        form.setLocale('fr');
        expect(form.getSnapshot().locale).toBe('en');
        form.setLocale('vi');
        expect(form.getField('title').value).toBe('');
    });

    it('reads its error in the active locale', () => {
        const form = session({ title: { en: 'Meetup' } });
        form.setErrors({ 'title.vi': 'The title (Vietnamese) field is required.' });
        expect(form.getField('title').error).toBeUndefined();
        form.setLocale('vi');
        expect(form.getField('title').error).toBe('The title (Vietnamese) field is required.');
    });

    it('takes the first locale in an expression, whichever the form shows', () => {
        const form = session({ title: { en: 'Meetup', vi: 'Gặp mặt' } });
        expect(form.getSnapshot().states.get('status')?.hidden).toBe(false);
        form.setLocale('vi');
        form.setValue('title', 'Meetup');
        form.setLocale('en');
        form.setValue('title', 'Talk');
        expect(form.getSnapshot().states.get('status')?.hidden).toBe(true);
    });
});

describe("a translatable field's suggestion", () => {
    it('is for the locale that shows as it comes, which Accept writes whichever locale shows then', () => {
        const form = session({ title: { en: 'Meetup', vi: 'Gặp mặt' } });
        form.setLocale('vi');
        form.suggest([{ field: 'title', label: 'Title', value: 'Buổi gặp mặt' }]);
        expect(form.getField('title').suggestion?.value).toBe('Buổi gặp mặt');
        form.setLocale('en');
        expect(form.getField('title').suggestion).toBeUndefined();
        form.acceptSuggestion('title.vi');
        expect(form.getSnapshot().values.title).toEqual({ en: 'Meetup', vi: 'Buổi gặp mặt' });
    });

    it('keeps a path that names its locale as it is', () => {
        const form = session({ title: { en: 'Meetup', vi: 'Gặp mặt' } });
        form.suggest([{ field: 'title.vi', label: 'Title', value: 'Buổi gặp mặt' }]);
        expect(form.getSnapshot().suggestions).toHaveProperty(['title.vi']);
        form.acceptSuggestion('title.vi');
        expect(form.getSnapshot().values.title).toEqual({ en: 'Meetup', vi: 'Buổi gặp mặt' });
    });

    it("leaves the user's own edit of that locale on Accept all", () => {
        const form = session({ title: { en: 'Meetup', vi: 'Gặp mặt' } });
        form.setLocale('vi');
        form.suggest([{ field: 'title', label: 'Title', value: 'Buổi gặp mặt' }]);
        form.setValue('title', 'Họp mặt');
        form.acceptSuggestions();
        expect(form.getSnapshot().values.title).toEqual({ en: 'Meetup', vi: 'Họp mặt' });
    });
});

describe('a value that the server translated', () => {
    it('names the locale that gave it where the shown one had none', () => {
        const row = { summary: 'Linen', tagline: 'Vải', $locales: { summary: 'en' } };
        expect(fallbackLocale(row, 'summary')).toBe('en');
        expect(fallbackLocale(row, 'tagline')).toBeUndefined();
        expect(fallbackLocale({ summary: 'Linen' }, 'summary')).toBeUndefined();
    });

    it('is asked for in another locale by the address of its page', () => {
        expect(addressInLocale('/admin/products/towel?tab=all#notes', 'vi')).toBe(
            '/admin/products/towel?tab=all&locale=vi#notes',
        );
        expect(addressInLocale('/admin/products/towel?locale=en', 'vi')).toBe('/admin/products/towel?locale=vi');
    });
});

describe('localeMarks', () => {
    it('marks a locale with an error, and one in which a shown field has no value', () => {
        const form = session({ title: { en: 'Meetup', vi: ' ' } });
        form.setErrors({ 'title.en': 'Too long.' });
        const { fields, values, errors, states } = form.getSnapshot();
        expect(Object.fromEntries(localeMarks(fields, values, errors, states, locales))).toEqual({
            en: { errors: true, missing: false },
            vi: { errors: false, missing: true },
        });
    });
});

describe('requiredLocales', () => {
    const states = new Map<string, FieldState>();
    const field = (more: object) => ({ ...title, ...more }) as unknown as FormField;
    const needed = (...fields: FormField[]) => requiredLocales(fields, states, 'edit', locales);

    it("names the locales that the shown fields require, or the form's first, in the form's order", () => {
        expect(needed(field({}))).toEqual(['en']);
        expect(needed(field({ requiredLocales: ['vi'] }))).toEqual(['vi']);
        expect(needed(field({ requiredLocales: ['vi'] }), field({ name: 'body' }))).toEqual(['en', 'vi']);
        expect(needed(field({ required: false, requiredOn: ['edit'] }))).toEqual(['en']);
    });

    it('names none for a field that is optional here, hidden, unmarked or in one language', () => {
        expect(needed(field({ required: false, requiredOn: ['create'] }))).toEqual([]);
        expect(needed(field({ withoutRequiredMark: true }))).toEqual([]);
        expect(needed(field({ translatable: false }))).toEqual([]);
        const hidden = new Map([['title', { hidden: true, required: false, disabled: false }]]);
        expect(requiredLocales([field({})], hidden, 'edit', locales)).toEqual([]);
    });
});
