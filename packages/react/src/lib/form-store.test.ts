import { describe, expect, it } from 'vitest';
import {
    initialValue,
    initialValues,
    mergeConflict,
    numberValue,
    resolveForm,
    shownFields,
    textValue,
    UNSETTLED,
} from '@/lib/form-store';
import type { AnyComponent, FieldBase, FieldComponent } from '@/types';

const base: FieldBase = { name: 'field', label: 'Field', required: false };

function field(component: FieldComponent['component'], props: Partial<FieldComponent> = {}): FieldComponent {
    return { ...base, ...props, component } as FieldComponent;
}

describe('initialValue', () => {
    it.each([
        ['a text', field('TextInput'), 'Hello', 'Hello'],
        ['no text', field('TextInput'), null, ''],
        ['no text of a nullable column', field('TextInput', { nullable: true }), undefined, null],
        ['a password, which starts empty', field('TextInput', { type: 'password' }), 'hash', ''],
        ['no password', field('TextInput', { type: 'password' }), undefined, ''],
        ['a number', field('TextInput', { type: 'number' }), 1.5, 1.5],
        ['a decimal string', field('TextInput', { type: 'number' }), '12.50', 12.5],
        ['no number', field('TextInput', { type: 'number' }), null, null],
        ['a textarea', field('Textarea'), 'Body', 'Body'],
        ['a choice', field('Select'), 3, 3],
        ['no choice', field('Select'), undefined, null],
        ['a list', field('Select', { multiple: true }), ['a', 'b'], ['a', 'b']],
        ['no list', field('Select', { multiple: true }), null, []],
        ['no radio choice', field('Radio'), '', null],
        ['a switch', field('Toggle'), true, true],
        ['no switch', field('Toggle'), null, false],
        ['no checkbox', field('Checkbox'), undefined, false],
        ['a date', field('DateTimePicker', { withoutTime: true }), '2026-12-02', '2026-12-02'],
        ['no date', field('DateTimePicker', { withoutTime: true }), '', null],
        ['a boolean radio choice', field('Radio', { boolean: true }), false, false],
        ['an instant', field('DateTimePicker'), '2026-12-02T10:30:00.123456Z', '2026-12-02T10:30:00.123456Z'],
        ['no instant', field('DateTimePicker'), undefined, null],
        ['a hidden value', field('Hidden'), { a: [1] }, { a: [1] }],
        ['no hidden value', field('Hidden'), undefined, undefined],
    ])('starts %s', (_name, component, value, expected) => {
        expect(initialValue(component, value)).toEqual(expected);
    });
});

describe('initialValues', () => {
    const fields = [
        field('TextInput', { name: 'title', default: 'Untitled' }),
        field('Toggle', { name: 'published' }),
        field('Hidden', { name: 'token' }),
    ];

    it("starts from the fields' defaults", () => {
        expect(initialValues(fields)).toEqual({ title: 'Untitled', published: false });
    });

    it("starts from the record's values", () => {
        const record = { title: 'Hello', published: true, token: 'abc', views: 3 };
        expect(initialValues(fields, record)).toEqual({ title: 'Hello', published: true, token: 'abc' });
    });
});

describe('resolveForm', () => {
    const published = { op: 'isTrue', field: 'published' } as const;
    const fields = [
        field('Toggle', { name: 'published' }),
        field('DateTimePicker', { name: 'published_at', visibleWhen: published }),
        field('TextInput', { name: 'slug', disabledWhen: published }),
    ];

    it('leaves out the fields that conditions hide or disable', () => {
        const values = { published: false, published_at: '2026-12-02T10:30:00Z', slug: 'a' };
        const { states, values: submitted } = resolveForm(fields, values);
        expect(states.get('published_at')?.hidden).toBe(true);
        expect(submitted).toEqual({ published: false, slug: 'a' });
        expect(resolveForm(fields, { ...values, published: true }).values).toEqual({
            published: true,
            published_at: '2026-12-02T10:30:00Z',
        });
    });

    it('names the fields whose conditions never settle', () => {
        const cycle = [field('TextInput', { name: 'a', hiddenWhen: { op: 'filled', field: 'a' } })];
        const { unsettled, values } = resolveForm(cycle, { a: 'x' });
        expect(unsettled).toEqual(['a']);
        expect(values).toEqual({});
        expect(UNSETTLED).toMatch(/never settle/);
    });
});

describe('textValue', () => {
    it('is null for an empty text of a nullable column only', () => {
        expect(textValue({ ...base, nullable: true }, '')).toBeNull();
        expect(textValue(base, '')).toBe('');
        expect(textValue({ ...base, nullable: true }, ' ')).toBe(' ');
    });
});

describe('numberValue', () => {
    it.each([
        ['', null],
        [' 12 ', 12],
        ['-1.25', -1.25],
        ['1e3', 1000],
        ['abc', 'abc'],
        ['9007199254740993', '9007199254740993'],
    ])('reads %j', (text, expected) => {
        expect(numberValue(text)).toEqual(expected);
    });
});

describe('shownFields', () => {
    it("finds the page's fields inside layouts", () => {
        const components: AnyComponent[] = [
            field('TextInput', { name: 'title' }),
            field('TextInput', { name: 'password', type: 'password', hiddenOn: ['edit'] }),
            {
                component: 'Section',
                heading: 'Meta',
                children: [
                    { component: 'Grid', columns: 2, children: [field('Toggle', { name: 'published' })] },
                    { component: 'TextEntry', name: 'created_at', label: 'Created at' },
                ],
            } as AnyComponent,
            { component: 'acme::Rating', name: 'rating' } as AnyComponent,
        ];
        expect(shownFields(components, 'create').map(({ name }) => name)).toEqual(['title', 'password', 'published']);
        expect(shownFields(components, 'edit').map(({ name }) => name)).toEqual(['title', 'published']);
    });
});

describe('mergeConflict', () => {
    const fields = [
        field('TextInput', { name: 'title' }),
        field('Textarea', { name: 'body', nullable: true }),
        field('Toggle', { name: 'published' }),
        field('TextInput', { name: 'password', type: 'password' }),
    ];
    const base = { title: 'Hello', body: 'Text', published: false, password: '' };

    it('adopts their changes to the fields this form left alone, with no conflict', () => {
        const mine = { ...base, body: 'My text', password: 'a new one' };
        const theirs = { id: 1, title: 'Their title', body: 'Text', published: true };
        expect(mergeConflict(fields, base, mine, theirs)).toEqual({
            base: { title: 'Their title', body: 'Text', published: true, password: '' },
            values: { title: 'Their title', body: 'My text', published: true, password: 'a new one' },
            conflicts: [],
        });
    });

    it("keeps this form's value of a field that both changed, and lists the conflict", () => {
        const mine = { ...base, title: 'My title' };
        const theirs = { title: 'Their title', body: null, published: false };
        const merge = mergeConflict(fields, base, mine, theirs);
        expect(merge.values).toEqual({ ...base, title: 'My title', body: null });
        expect(merge.conflicts).toEqual([{ field: fields[0], mine: 'My title', theirs: 'Their title' }]);
    });

    it('sees no conflict where both made the same change', () => {
        const mine = { ...base, published: true };
        expect(mergeConflict(fields, base, mine, { ...base, published: true }).conflicts).toEqual([]);
    });
});
