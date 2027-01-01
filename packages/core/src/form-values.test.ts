import { describe, expect, it, vi } from 'vitest';
import type { FieldComponent } from './components';
import type { FieldBase } from './contract.gen';
import {
    chosenOptionLabel,
    copyNotification,
    derivedValues,
    fieldFocus,
    followers,
    initialValue,
    initialValues,
    isLocked,
    runTransform,
    siblingChoices,
    textValue,
} from './form-values';
import { translator } from './i18n';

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
        ['an exact integer', field('TextInput', { type: 'number' }), '9007199254740993', '9007199254740993'],
        ['an exact decimal', field('TextInput', { type: 'number' }), '99999999999999.99', '99999999999999.99'],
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
        ['a toggle button choice', field('ToggleButtons'), 'draft', 'draft'],
        ['no toggle button choice', field('ToggleButtons'), undefined, null],
        ['no toggle buttons list', field('ToggleButtons', { multiple: true }), null, []],
        ['tags', field('TagsInput'), ['a'], ['a']],
        ['no tags', field('TagsInput'), null, []],
        ['pairs', field('KeyValue'), { a: '1' }, { a: '1' }],
        ['no pairs', field('KeyValue'), null, {}],
        ['pairs that hold a list', field('KeyValue', { reorderable: true }), [['a', [1]]], [['a', [1]]]],
        ['an object that holds a list, in order', field('KeyValue', { reorderable: true }), { a: [1] }, [['a', [1]]]],
        [
            'pairs in order',
            field('KeyValue', { reorderable: true }),
            [
                ['b', '2'],
                ['a', '1'],
            ],
            [
                ['b', '2'],
                ['a', '1'],
            ],
        ],
        ['no pairs in order', field('KeyValue', { reorderable: true }), null, []],
        ['a color', field('ColorPicker'), '#fff', '#fff'],
        ['a phone number', field('PhoneInput'), '+842438260199', '+842438260199'],
        ['no number of a nullable column', field('PhoneInput', { nullable: true }), null, null],
        ['an icon', field('IconPicker'), 'newspaper', 'newspaper'],
        ['no icon', field('IconPicker', { nullable: true }), '', null],
        ['no color of a nullable column', field('ColorPicker', { nullable: true }), null, null],
        ['a time', field('TimePicker'), '18:30:00', '18:30:00'],
        ['no time', field('TimePicker'), '', null],
        ['a file', field('FileUpload'), 'covers/a.png', 'covers/a.png'],
        ['no file', field('FileUpload'), '', null],
        ['files', field('FileUpload', { multiple: true }), ['a.png'], ['a.png']],
        ['no files', field('FileUpload', { multiple: true }), null, []],
        ['a slider', field('Slider', { minValue: 0, maxValue: 100 }), 40, 40],
        ['a decimal slider', field('Slider', { minValue: 0, maxValue: 100 }), '12.50', 12.5],
        ['no slider value, at the lowest', field('Slider', { minValue: 10, maxValue: 100 }), null, 10],
        [
            'no slider value of a nullable column',
            field('Slider', { minValue: 0, maxValue: 9, nullable: true }),
            '',
            null,
        ],
        ['a range', field('Slider', { minValue: 0, maxValue: 100, range: true }), [20, '80'], [20, 80]],
        ['no range, from end to end', field('Slider', { minValue: 0, maxValue: 100, range: true }), [5], [0, 100]],
        ['code', field('CodeEditor'), '{"a": 1}', '{"a": 1}'],
        ['no code', field('CodeEditor'), null, ''],
        ['no code of a nullable column', field('CodeEditor', { nullable: true }), '', null],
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

    it('starts a password from its default, never from the record', () => {
        const password = [field('TextInput', { name: 'password', type: 'password', default: 'secret' })];
        expect(initialValues(password)).toEqual({ password: 'secret' });
        expect(initialValues(password, { password: 'hash' })).toEqual({ password: '' });
    });

    it("starts from the record's values", () => {
        const record = { title: 'Hello', published: true, token: 'abc', views: 3 };
        expect(initialValues(fields, record)).toEqual({ title: 'Hello', published: true, token: 'abc' });
    });

    it('starts a repeater with its default items, and never fewer than its min items', () => {
        const children = [field('TextInput', { name: 'title', default: 'Untitled' })];
        const repeater = (props: object) => field('Repeater', { name: 'agenda', default: [], children, ...props });
        expect(initialValues([repeater({ defaultItems: 1 })])).toEqual({ agenda: [{ title: 'Untitled' }] });
        expect(initialValues([repeater({ defaultItems: 1, minItems: 2 })])).toEqual({
            agenda: [{ title: 'Untitled' }, { title: 'Untitled' }],
        });
        expect(initialValues([repeater({})])).toEqual({ agenda: [] });
        expect(initialValues([repeater({ defaultItems: 2 })], { agenda: [] })).toEqual({ agenda: [] });
    });
});

describe('runTransform', () => {
    const fields = [field('TextInput', { name: 'title' }), field('TextInput', { name: 'slug' })];
    const values = { title: 'Hello, World!', slug: '' };

    it("sets a field to the value it derives from another, unless it's locked", () => {
        const setValue = vi.fn();
        const form = { fields, values, setValue, copied: () => {} };
        const transform = { type: 'set', field: 'slug', from: 'title', using: 'slug' } as const;
        runTransform(transform, { ...form, isLocked: () => false });
        expect(setValue).toHaveBeenCalledWith('slug', 'hello-world');
        setValue.mockClear();
        runTransform(transform, { ...form, isLocked: () => true });
        expect(setValue).not.toHaveBeenCalled();
    });
});

describe('isLocked', () => {
    it('holds for a field disabled on the page, or read-only', () => {
        expect(isLocked(field('TextInput', { disabled: true }), 'create')).toBe(true);
        expect(isLocked(field('TextInput', { disabledOn: ['edit'] }), 'create')).toBe(false);
        expect(isLocked(field('TextInput', { disabledOn: ['edit'] }), 'edit')).toBe(true);
        expect(isLocked(field('Toggle', { readOnly: true }), 'create')).toBe(true);
        expect(isLocked(field('Toggle'), 'edit')).toBe(false);
    });
});

describe('followers', () => {
    const slug = field('TextInput', { name: 'slug', deriveFrom: { field: 'title', using: 'slug' } });
    const fields = [field('TextInput', { name: 'title' }), slug];

    it('are the fields whose value is the one they derive', () => {
        expect(followers(fields, { title: '', slug: '' }, 'create')).toEqual(new Set(['slug']));
        expect(followers(fields, { title: 'Hello World', slug: 'hello-world' }, 'create')).toEqual(new Set(['slug']));
        expect(followers(fields, { title: 'Hello World', slug: 'hello' }, 'create')).toEqual(new Set());
    });

    it('leave out a field that the edit page locks', () => {
        const locked = [field('TextInput', { name: 'title' }), { ...slug, disabledOn: ['edit' as const] }];
        const values = { title: 'Hello World', slug: 'hello-world' };
        expect(followers(locked, values, 'create')).toEqual(new Set(['slug']));
        expect(followers(locked, values, 'edit')).toEqual(new Set());
        expect(followers(fields, values, 'edit')).toEqual(new Set(['slug']));
    });

    it('are the empty fields whose sources are empty, whatever text their template has', () => {
        const label = (template: string) =>
            field('TextInput', { name: 'label', deriveFrom: { field: 'code', using: { template } } });
        for (const template of ['{code} {name}', 'No. {code}']) {
            expect(followers([label(template)], { code: '', name: null, label: '' }, 'create')).toEqual(
                new Set(['label']),
            );
            expect(followers([label(template)], { code: 'A1', name: null, label: '' }, 'create')).toEqual(new Set());
        }
    });

    it('follow every field that their template names', () => {
        const name = field('TextInput', {
            name: 'name',
            deriveFrom: { field: 'first_name', using: { template: '{first_name} {last_name}' } },
        });
        const people = [field('TextInput', { name: 'first_name' }), field('TextInput', { name: 'last_name' }), name];
        const values = { first_name: 'Ada', last_name: 'Lovelace', name: 'Ada ' };
        const following = followers(people, { ...values, last_name: '' }, 'create');
        expect(following).toEqual(new Set(['name']));
        expect(derivedValues(people, following, 'last_name', values)).toEqual({ name: 'Ada Lovelace' });
        expect(derivedValues(people, following, 'title', values)).toEqual({});
    });
});

describe('textValue', () => {
    it('is null for an empty text of a nullable column only', () => {
        expect(textValue({ ...base, nullable: true }, '')).toBeNull();
        expect(textValue(base, '')).toBe('');
        expect(textValue({ ...base, nullable: true }, ' ')).toBe(' ');
    });
});

describe('list items', () => {
    const chosen = [
        { value: '7', label: 'Lifetimes, explained' },
        { value: '9', label: 'Async in practice' },
    ];

    it("picks an item's own choice from the options that every item chose", () => {
        expect(chosenOptionLabel(chosen, 9, true)).toBe('Async in practice');
        expect(chosenOptionLabel(chosen, '7', true)).toBe('Lifetimes, explained');
        expect(chosenOptionLabel(chosen, 3, true)).toBeUndefined();
        expect(chosenOptionLabel(chosen, null, true)).toBeUndefined();
        // Outside the items, a list of options is a many-to-many field's, and a label a record's.
        expect(chosenOptionLabel(chosen, ['7'], false)).toBe(chosen);
        expect(chosenOptionLabel('Ada', 1, false)).toBe('Ada');
        expect(chosenOptionLabel(undefined, 1, true)).toBeUndefined();
    });

    it("picks an item's record of a polymorphic relation by its type, which another type's record may share a key with", () => {
        const leads = [
            { value: '3', label: 'Rust 2027', parent: 'post' },
            { value: '3', label: 'Rust Hanoi #12', parent: 'meetup' },
        ];
        expect(chosenOptionLabel(leads, 3, true, 'meetup')).toBe('Rust Hanoi #12');
        expect(chosenOptionLabel(leads, '3', true, 'post')).toBe('Rust 2027');
        expect(chosenOptionLabel(leads, 3, true, 'video')).toBeUndefined();
        expect(chosenOptionLabel(leads, 3, true, null)).toBeUndefined();
        // A dependent select's options name no parent, so its own value picks one.
        expect(chosenOptionLabel(chosen, 9, true, 'en')).toBe('Async in practice');
    });

    it('takes what the other items chose, but blanks and the own choice', () => {
        expect(siblingChoices(['edit', null, '', '\u0085', 'photo', 'edit'], 'photo')).toEqual(['edit']);
        expect(siblingChoices([['a', 'b'], ['c'], 4], ['b'])).toEqual(['a', 'c', '4']);
        expect(siblingChoices([true, false], null)).toEqual(['true', 'false']);
        expect(siblingChoices([], 'edit')).toEqual([]);
    });
});

describe('fieldFocus', () => {
    const fields = [
        field('TextInput', { name: 'title' }),
        field('TextInput', { name: 'fee', visibleTo: true }),
        field('Toggle', { name: 'featured', visibleWhen: { field: 'published', is: true } as never }),
        field('TextInput', { name: 'note', hiddenWhen: { field: 'published', is: true } as never }),
    ];

    it("carries the field's path and never its value", () => {
        expect(fieldFocus(fields, 'title')).toEqual({ path: 'title' });
        expect(Object.keys(fieldFocus(fields, 'title') ?? {})).toEqual(['path']);
        expect(fieldFocus(fields, null)).toEqual({ path: null });
    });

    it('tells nothing of a field that some users may not see, nor of an unknown one', () => {
        for (const name of ['fee', 'featured', 'note', 'unknown']) expect(fieldFocus(fields, name)).toBeUndefined();
    });
});

describe('copyNotification', () => {
    it('tells whether a form action copied its value', () => {
        const t = translator({});
        expect(copyNotification(t, true)).toEqual({ status: 'success', title: 'forms.actions.copied' });
        expect(copyNotification(t, false)).toEqual({ status: 'danger', title: 'forms.actions.copy_failed' });
    });
});
