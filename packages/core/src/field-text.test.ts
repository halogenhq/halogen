import { describe, expect, it } from 'vitest';
import vector from '../../../conformance/vectors/minor-amounts.json';
import type { Component, FieldBase } from './contract.gen';
import {
    amountText,
    characterCount,
    hasError,
    showsRequiredMark,
    validatesOnBlur,
    withoutRequiredMarks,
} from './field-text';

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
    it('counts code points, as the server does', () => {
        expect(characterCount('Rust')).toBe(4);
        expect(characterCount('Tiếng Việt')).toBe(10);
        expect(characterCount('🦀🦀')).toBe(2);
        expect(characterCount(null)).toBe(0);
        expect(characterCount(42)).toBe(0);
        expect(characterCount(undefined)).toBe(0);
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

describe('the text of an amount', () => {
    const fee = (props: object) =>
        ({ component: 'TextInput', name: 'fee', label: 'Fee', ...props }) as unknown as Component;

    it.each(vector.cases)('says $value in the minor unit of $currency as $amount', ({ currency, value, amount }) => {
        const text = amountText(fee({ currency, minorUnits: true }), value, 'en');
        expect(text?.replaceAll(/[^\d.-]/g, '')).toBe(amount);
    });

    it('has the currency, and leaves the other fields to their own text', () => {
        expect(amountText(fee({ currency: 'USD', minorUnits: true }), 1999, 'en')).toBe('$19.99');
        expect(amountText(fee({ currency: 'USD' }), '19.5', 'en')).toBe('$19.50');
        expect(amountText(fee({ currency: 'USD' }), 'free', 'en')).toBeUndefined();
        expect(amountText(fee({}), 1999, 'en')).toBeUndefined();
        expect(amountText(undefined, 1999, 'en')).toBeUndefined();
    });
});
