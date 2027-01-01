import { describe, expect, it } from 'vitest';
import vector from '../../../conformance/vectors/minor-amounts.json';
import richTexts from '../../../conformance/vectors/rich-text-lengths.json';
import type { Component, FieldBase } from './contract.gen';
import {
    characterCount,
    hasError,
    showsRequiredMark,
    validatesOnBlur,
    valueText,
    withoutRequiredMarks,
} from './field-text';
import type { Locale } from './i18n';

describe('withoutRequiredMarks', () => {
    const field = (name: string, required: boolean, component = 'TextInput') =>
        ({ component, name, label: name, required }) as unknown as Component;
    const marked = (components: Component[]) =>
        withoutRequiredMarks(components).filter((component) => showsRequiredMark(component as FieldBase)).length;

    it('marks nothing where every field is needed, a checkbox aside', () => {
        const components = [field('email', true), field('password', true), field('remember', false, 'Checkbox')];
        expect(marked(components)).toBe(0);
        expect(withoutRequiredMarks(components)[0]).toMatchObject({ required: true });
    });

    it('keeps the marks where a field may stay empty', () => {
        expect(marked([field('email', true), field('phone', false)])).toBe(1);
    });
});

describe('showsRequiredMark', () => {
    it('marks a required field unless it opts out or hides its label', () => {
        expect(showsRequiredMark({ required: true })).toBe(true);
        expect(showsRequiredMark({ required: false })).toBe(false);
        expect(showsRequiredMark({ required: true, withoutRequiredMark: true })).toBe(false);
        expect(showsRequiredMark({ required: true, hiddenLabel: true })).toBe(false);
    });
});

describe('characterCount', () => {
    const input = { component: 'TextInput' };

    it('counts code points, as the server does', () => {
        expect(characterCount(input, 'Rust')).toBe(4);
        expect(characterCount(input, 'Tiếng Việt')).toBe(10);
        expect(characterCount(input, '🦀🦀')).toBe(2);
        expect(characterCount(input, null)).toBe(0);
        expect(characterCount(input, 42)).toBe(0);
        expect(characterCount(input, undefined)).toBe(0);
    });

    it.each(richTexts.cases)('counts the text of a rich editor: $name', ({ html, document, length }) => {
        const editor = { component: 'RichEditor' };
        expect(characterCount(editor, html)).toBe(length);
        if (document) expect(characterCount(editor, document)).toBe(length);
        expect(characterCount(editor, null)).toBe(0);
    });
});

describe('validatesOnBlur', () => {
    it('validates a live field on the create and edit pages only', () => {
        expect(validatesOnBlur({ liveValidation: true }, 'create')).toBe(true);
        expect(validatesOnBlur({ liveValidation: true }, 'edit')).toBe(true);
        expect(validatesOnBlur({ liveValidation: true }, 'view')).toBe(false);
        expect(validatesOnBlur({}, 'edit')).toBe(false);
    });
});

describe('hasError', () => {
    it("holds for a field's own error, or one of its items'", () => {
        expect(hasError({ title: 'Required' }, 'title')).toBe(true);
        expect(hasError({ 'speakers.0.name': 'Required' }, 'speakers')).toBe(true);
        expect(hasError({ speakersNote: 'Required' }, 'speakers')).toBe(false);
        expect(hasError({}, 'title')).toBe(false);
    });
});

describe('the text of a value', () => {
    const locale: Locale = {
        t: (key) => key,
        language: 'en',
        formattingLocale: 'en',
        timeZone: 'Asia/Ho_Chi_Minh',
        direction: 'ltr',
    };
    const field = (component: string, props: object = {}) =>
        ({ component, name: 'field', label: 'Field', ...props }) as unknown as Component;
    // `Intl` puts a narrow no-break space before AM and PM.
    const text = (of: Component | undefined, value: unknown, at = locale) =>
        valueText(of, value, at)?.replaceAll('\u202f', ' ');

    it.each(vector.cases)('says $value in the minor unit of $currency as $amount', ({ currency, value, amount }) => {
        const said = text(field('TextInput', { currency, minorUnits: true }), value);
        expect(said?.replaceAll(/[^\d.-]/g, '')).toBe(amount);
    });

    it('has the currency, and leaves the other fields to their own text', () => {
        expect(text(field('TextInput', { currency: 'USD', minorUnits: true }), 1999)).toBe('$19.99');
        expect(text(field('TextInput', { currency: 'USD' }), '19.5')).toBe('$19.50');
        expect(text(field('TextInput', { currency: 'USD' }), 'free')).toBeUndefined();
        expect(text(field('TextInput'), 1999)).toBeUndefined();
        expect(text(field('TextInput'), '2026-03-04')).toBeUndefined();
        expect(text(undefined, 1999)).toBeUndefined();
    });

    it("writes a moment in the picker's time zone, or else the panel's", () => {
        const at = '2026-03-04T18:30:00Z';
        expect(text(field('DateTimePicker'), at)).toBe('Mar 5, 2026, 1:30 AM');
        expect(text(field('DateTimePicker', { timezone: 'America/New_York' }), at)).toBe('Mar 4, 2026, 1:30 PM');
        expect(text(field('DateTimePicker'), at, { ...locale, formattingLocale: 'en-GB' })).toBe('5 Mar 2026, 01:30');
    });

    it('writes a date, a wall time and a time of day as they are, whatever the time zone', () => {
        expect(text(field('DateTimePicker', { withoutTime: true }), '2026-03-04')).toBe('Mar 4, 2026');
        expect(text(field('DateTimePicker', { withoutTime: true }), '2026-03-04T18:30:00Z')).toBe('Mar 4, 2026');
        expect(text(field('DateTimePicker', { withoutTimezone: true }), '2026-03-04T18:30:00')).toBe(
            'Mar 4, 2026, 6:30 PM',
        );
        expect(text(field('TimePicker'), '18:30:00')).toBe('6:30 PM');
    });

    it('tells the seconds that a time has', () => {
        expect(text(field('DateTimePicker'), '2026-03-04T18:30:15Z')).toBe('Mar 5, 2026, 1:30:15 AM');
        expect(text(field('TimePicker'), '18:30:15')).toBe('6:30:15 PM');
    });

    it('leaves what is no date to its own text', () => {
        expect(text(field('DateTimePicker'), 'tomorrow')).toBeUndefined();
        expect(text(field('TimePicker'), 'noon')).toBeUndefined();
        expect(text(field('DateTimePicker'), 1999)).toBeUndefined();
    });
});
