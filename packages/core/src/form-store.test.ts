import { describe, expect, it, vi } from 'vitest';
import {
    chosenOptionLabel,
    derivedValues,
    fieldFocus,
    followers,
    initialValue,
    initialValues,
    isLocked,
    itemPatches,
    keepEdits,
    keepLater,
    mergeConflict,
    mergeSaved,
    movedPaths,
    numberValue,
    resolveForm,
    runTransform,
    shownFields,
    siblingChoices,
    stepPatch,
    textValue,
    withStateValue,
} from './form-store';
import type { AnyComponent, FieldComponent } from './components';
import type { FieldBase } from './contract.gen';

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
        ['a toggle button choice', field('ToggleButtons'), 'draft', 'draft'],
        ['no toggle button choice', field('ToggleButtons'), undefined, null],
        ['no toggle buttons list', field('ToggleButtons', { multiple: true }), null, []],
        ['tags', field('TagsInput'), ['a'], ['a']],
        ['no tags', field('TagsInput'), null, []],
        ['pairs', field('KeyValue'), { a: '1' }, { a: '1' }],
        ['no pairs', field('KeyValue'), null, {}],
        ['a color', field('ColorPicker'), '#fff', '#fff'],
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

describe('resolveForm', () => {
    const published = { op: 'isTrue', field: 'published' } as const;
    const fields = [
        field('Toggle', { name: 'published' }),
        field('DateTimePicker', { name: 'published_at', visibleWhen: published }),
        field('TextInput', { name: 'slug', disabledWhen: published }),
    ];

    it('leaves out the fields that conditions hide or disable', () => {
        const values = { published: false, published_at: '2026-12-02T10:30:00Z', slug: 'a' };
        const { states, values: submitted } = resolveForm(fields, values, 'create');
        expect(states.get('published_at')?.hidden).toBe(true);
        expect(submitted).toEqual({ published: false, slug: 'a' });
        expect(resolveForm(fields, { ...values, published: true }, 'create').values).toEqual({
            published: true,
            published_at: '2026-12-02T10:30:00Z',
        });
    });

    it('names the fields whose conditions never settle', () => {
        const cycle = [field('TextInput', { name: 'a', hiddenWhen: { op: 'filled', field: 'a' } })];
        const { unsettled, values } = resolveForm(cycle, { a: 'x' }, 'create');
        expect(unsettled).toEqual(['a']);
        expect(values).toEqual({});
    });

    it("leaves out the fields locked on the page, which the others' conditions read as null", () => {
        const locked = [
            field('Toggle', { name: 'published', disabledOn: ['edit'] }),
            field('DateTimePicker', { name: 'published_at', visibleWhen: published }),
            field('TextInput', { name: 'code', readOnly: true }),
        ];
        const values = { published: true, published_at: '2026-12-02T10:30:00Z', code: 'A1' };
        expect(resolveForm(locked, values, 'create').values).toEqual({
            published: true,
            published_at: '2026-12-02T10:30:00Z',
        });
        const { states, values: submitted } = resolveForm(locked, values, 'edit');
        expect(states.get('published_at')?.hidden).toBe(true);
        expect(submitted).toEqual({});
    });

    it('keeps the value of a field that a condition hides when it is dehydrated when hidden', () => {
        const kept = [
            field('Toggle', { name: 'published' }),
            field('DateTimePicker', { name: 'published_at', visibleWhen: published, dehydratedWhenHidden: true }),
        ];
        const { states, values } = resolveForm(kept, { published: false, published_at: '2026-12-02T10:30' }, 'edit');
        expect(states.get('published_at')?.hidden).toBe(true);
        expect(values).toEqual({ published: false, published_at: '2026-12-02T10:30' });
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
        expect(followers(fields, { title: '', slug: '' })).toEqual(new Set(['slug']));
        expect(followers(fields, { title: 'Hello World', slug: 'hello-world' })).toEqual(new Set(['slug']));
        expect(followers(fields, { title: 'Hello World', slug: 'hello' })).toEqual(new Set());
    });

    it('follow every field that their template names', () => {
        const name = field('TextInput', {
            name: 'name',
            deriveFrom: { field: 'first_name', using: { template: '{first_name} {last_name}' } },
        });
        const people = [field('TextInput', { name: 'first_name' }), field('TextInput', { name: 'last_name' }), name];
        const values = { first_name: 'Ada', last_name: 'Lovelace', name: 'Ada ' };
        const following = followers(people, { ...values, last_name: '' });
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
            {
                component: 'Group',
                children: [
                    { component: 'Callout', heading: 'Note' },
                    {
                        component: 'Fieldset',
                        label: 'Stats',
                        columns: {},
                        children: [field('TextInput', { name: 'views' })],
                    },
                ],
            } as AnyComponent,
            { component: 'acme::Rating', name: 'rating' } as AnyComponent,
            {
                component: 'Postcard',
                custom: 'layout',
                props: { stamp: 'Hà Nội' },
                children: [{ component: 'MapPicker', custom: 'field', name: 'location', label: 'Where', props: {} }],
            } as AnyComponent,
        ];
        expect(shownFields(components, 'create').map(({ name }) => name)).toEqual([
            'title',
            'password',
            'published',
            'views',
            'location',
        ]);
        expect(shownFields(components, 'edit').map(({ name }) => name)).toEqual([
            'title',
            'published',
            'views',
            'location',
        ]);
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

    it('adopts the records that another save linked, when this form left them alone', () => {
        const tags = [field('TextInput', { name: 'title' }), field('Select', { name: 'tags', multiple: true })];
        const opened = { title: 'Hello', tags: ['1'] };
        const merge = mergeConflict(tags, opened, { ...opened, title: 'Mine' }, { title: 'Hello', tags: ['2', '3'] });
        expect(merge.values).toEqual({ title: 'Mine', tags: ['2', '3'] });
        expect(merge.conflicts).toEqual([]);
    });
});

describe('keepEdits', () => {
    const fields = [
        field('TextInput', { name: 'name' }),
        field('TextInput', { name: 'bio' }),
        field('TextInput', { name: 'password', type: 'password' }),
    ];
    const base = { name: 'Tess', bio: 'Writes', password: '' };

    it("starts the saved fields from the record, and keeps the user's changes to the others", () => {
        const mine = { name: 'Tessa', bio: 'Writes', password: 'correct horse' };
        const saved = { id: 1, name: 'Tess', bio: 'Writes about Rust', version: 2 };
        const values = initialValues(fields, saved);
        expect(keepEdits(fields, base, mine, mine, saved, values, ['password'])).toEqual({
            name: 'Tessa',
            bio: 'Writes about Rust',
            password: '',
        });
    });

    it('keeps what the user typed in any field while the save ran', () => {
        const mine = { name: 'Tess', bio: 'Writes', password: 'correct horse' };
        const latest = { name: 'Tessa', bio: 'Writes', password: 'correct horse battery' };
        const saved = { id: 1, name: 'Tess', bio: 'Writes', version: 2 };
        const values = initialValues(fields, saved);
        expect(keepEdits(fields, base, mine, latest, saved, values, ['password'])).toEqual({
            name: 'Tessa',
            bio: 'Writes',
            password: 'correct horse battery',
        });
    });
});

describe('keepLater', () => {
    const fields = [field('TextInput', { name: 'title' }), field('Textarea', { name: 'content' })];

    it('starts from the record as saved, and keeps what the user typed while the save ran', () => {
        const mine = { title: 'Lifetimes', content: 'Borrowing' };
        const latest = { title: 'Lifetimes', content: 'Borrowing rules' };
        const saved = { title: 'Lifetimes, explained', content: 'Borrowing' };
        expect(keepLater(fields, mine, latest, saved)).toEqual({
            title: 'Lifetimes, explained',
            content: 'Borrowing rules',
        });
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
        // Outside the items, a list of options is a `belongs_to_many` field's, and a label a record's.
        expect(chosenOptionLabel(chosen, ['7'], false)).toBe(chosen);
        expect(chosenOptionLabel('Ada', 1, false)).toBe('Ada');
        expect(chosenOptionLabel(undefined, 1, true)).toBeUndefined();
    });

    it('takes what the other items chose, but blanks and the own choice', () => {
        expect(siblingChoices(['edit', null, '', 'photo', 'edit'], 'photo')).toEqual(['edit']);
        expect(siblingChoices([['a', 'b'], ['c'], 4], ['b'])).toEqual(['a', 'c', '4']);
        expect(siblingChoices([true, false], null)).toEqual(['true', 'false']);
        expect(siblingChoices([], 'edit')).toEqual([]);
    });
});

describe('mergeSaved', () => {
    const fields = [
        field('TextInput', { name: 'title' }),
        field('Textarea', { name: 'excerpt' }),
        field('TextInput', { name: 'password', type: 'password' }),
    ];
    const base = { title: 'Hello', excerpt: 'Short', password: '' };

    it('gives an untouched field the saved value and keeps the field the user is editing', () => {
        const mine = { ...base, title: 'Hello, world' };
        const theirs = { title: 'Hello', excerpt: 'Their excerpt' };
        expect(mergeSaved(fields, base, mine, mine, theirs)).toEqual({
            base: { ...base, excerpt: 'Their excerpt' },
            values: { ...mine, excerpt: 'Their excerpt' },
            conflicts: [],
        });
    });

    it('keeps the text typed while the reload ran, against the snapshot taken when it began', () => {
        const typed = { ...base, excerpt: 'Short, and more' };
        const merge = mergeSaved(fields, base, base, typed, { title: 'Hello', excerpt: 'Their excerpt' });
        expect(merge.values.excerpt).toBe('Short, and more');
        expect(merge.base.excerpt).toBe('Short');
        expect(merge.conflicts).toEqual([{ field: fields[1], mine: 'Short, and more', theirs: 'Their excerpt' }]);
    });

    it('keeps the old base of a conflict, so that a save over the old version still conflicts', () => {
        const mine = { ...base, title: 'My title' };
        const merge = mergeSaved(fields, base, mine, mine, { title: 'Their title', excerpt: 'Short' });
        expect(merge.base).toEqual(base);
        expect(merge.values).toEqual(mine);
        expect(merge.conflicts).toEqual([{ field: fields[0], mine: 'My title', theirs: 'Their title' }]);
        expect(mergeConflict(fields, merge.base, merge.values, { title: 'Their title' }).conflicts).toHaveLength(1);
    });

    it('sees no conflict where the user made the saved change, and leaves a password alone', () => {
        const mine = { ...base, title: 'Same', password: 'secret' };
        const merge = mergeSaved(fields, base, mine, mine, { title: 'Same', excerpt: 'Short' });
        expect(merge).toEqual({ base: { ...base, title: 'Same' }, values: mine, conflicts: [] });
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

describe('withStateValue', () => {
    const speakers = field('Repeater', {
        name: 'speakers',
        children: [field('TextInput', { name: 'name' }), field('TextInput', { name: 'role' })],
    } as Partial<FieldComponent>);
    const sections = field('Builder', {
        name: 'sections',
        blocks: [{ name: 'story', label: 'Story', children: [field('TextInput', { name: 'title' })] }],
    } as Partial<FieldComponent>);
    const fields = [field('TextInput', { name: 'title' }), speakers, sections];
    const values = {
        title: 'Rust Hanoi',
        speakers: [{ name: 'Ada' }, { name: 'Grace', role: null }],
        sections: [{ type: 'story', data: { title: '' } }],
    };

    it("sets a form's own field by its name", () => {
        expect(withStateValue(fields, values, 'title', 'Async Rust')?.title).toBe('Async Rust');
    });

    it("sets an item's field by its path, and leaves the other items as they are", () => {
        const set = withStateValue(fields, values, 'speakers.1.role', 'Grace speaks');
        expect(set?.speakers).toEqual([{ name: 'Ada' }, { name: 'Grace', role: 'Grace speaks' }]);
        expect(values.speakers[1].role).toBeNull();
    });

    it("sets a block's field under its data", () => {
        const set = withStateValue(fields, values, 'sections.0.data.title', 'The lead');
        expect(set?.sections).toEqual([{ type: 'story', data: { title: 'The lead' } }]);
    });

    it('sets nothing at a path that names no field of the form or of an item', () => {
        expect(withStateValue(fields, values, 'speakers.5.role', 'x')).toBeUndefined();
        expect(withStateValue(fields, values, 'speakers.1.bio', 'x')).toBeUndefined();
        expect(withStateValue(fields, values, 'sections.0.title', 'x')).toBeUndefined();
        expect(withStateValue(fields, values, 'subtitle', 'x')).toBeUndefined();
    });
});

describe("resolveForm over a list's items", () => {
    const speakers = field('Repeater', {
        name: 'speakers',
        children: [
            field('TextInput', { name: 'name' }),
            field('TextInput', { name: 'role' }),
            field('TextInput', { name: 'bio' }),
        ],
    } as Partial<FieldComponent>);
    const sections = field('Builder', {
        name: 'sections',
        blocks: [
            {
                name: 'talk',
                label: 'Talk',
                children: [field('TextInput', { name: 'title' }), field('TextInput', { name: 'slides' })],
            },
        ],
    } as Partial<FieldComponent>);
    const values = {
        speakers: [
            { name: 'Ada', role: 'Host', bio: 'Engines' },
            { name: 'Grace', role: 'Speaker', bio: 'Compilers' },
        ],
        sections: [{ type: 'talk', data: { title: 'Async Rust', slides: 'https://example.com/async.pdf' } }],
    };

    it("leaves out the fields of an item that a patch hides or disables, and keeps the other items' whole", () => {
        const patches = {
            'speakers.1.role': { disabled: true },
            'speakers.1.bio': { hidden: true },
            'sections.0.data.slides': { hidden: true },
            'speakers.0.name': { required: true },
        };
        expect(resolveForm([speakers, sections], values, 'edit', patches).values).toEqual({
            speakers: [{ name: 'Ada', role: 'Host', bio: 'Engines' }, { name: 'Grace' }],
            sections: [{ type: 'talk', data: { title: 'Async Rust' } }],
        });
    });

    it('submits the items as they are without a patch under them', () => {
        expect(resolveForm([speakers, sections], values, 'edit', { title: { hidden: true } }).values).toEqual(values);
    });
});

describe('movedPaths', () => {
    const patches = {
        'speakers.0.bio': { hidden: true },
        'speakers.1.role': { disabled: true },
        'speakers.1.talks.0.title': { required: true },
        speakersNote: { hidden: true },
        title: { hidden: true },
    };

    it('moves the entries of each item to its new index, as a reorder does', () => {
        expect(movedPaths(patches, 'speakers', [1, 0])).toEqual({
            'speakers.1.bio': { hidden: true },
            'speakers.0.role': { disabled: true },
            'speakers.0.talks.0.title': { required: true },
            speakersNote: { hidden: true },
            title: { hidden: true },
        });
    });

    it('moves the entries of the items after an insert, and gives the new item none', () => {
        expect(movedPaths(patches, 'speakers', [0, -1, 1])).toEqual({
            'speakers.0.bio': { hidden: true },
            'speakers.2.role': { disabled: true },
            'speakers.2.talks.0.title': { required: true },
            speakersNote: { hidden: true },
            title: { hidden: true },
        });
    });

    it('drops the entries of a deleted item, and moves those of the items after it', () => {
        expect(movedPaths(patches, 'speakers', [1])).toEqual({
            'speakers.0.role': { disabled: true },
            'speakers.0.talks.0.title': { required: true },
            speakersNote: { hidden: true },
            title: { hidden: true },
        });
    });

    it("moves the entries of a list in an item's block by the list's whole path", () => {
        const nested = { 'sections.2.data.speakers.0.bio': { hidden: true }, 'sections.0.data.title': {} };
        expect(movedPaths(nested, 'sections.2.data.speakers', [-1, 0])).toEqual({
            'sections.2.data.speakers.1.bio': { hidden: true },
            'sections.0.data.title': {},
        });
    });
});

describe('itemPatches', () => {
    it("narrows the form's patches to one item's, by the fields' names in the item", () => {
        const patches = { 'speakers.1.bio': { hidden: true }, 'speakers.10.bio': { hidden: false }, title: {} };
        expect(itemPatches(patches, 'speakers.1')).toEqual({ bio: { hidden: true } });
        expect(itemPatches(patches, 'sections.0.data')).toEqual({});
    });
});

describe('stepPatch', () => {
    it("reads the patch of a step's after_validation from its header", () => {
        const patch = { state: { capacity: 120, note: 'Bài viết, 50%' }, fields: { capacity: { required: true } } };
        const header = encodeURIComponent(JSON.stringify(patch)).replace(
            /[^A-Za-z0-9%]/g,
            (character) => `%${character.charCodeAt(0).toString(16).toUpperCase().padStart(2, '0')}`,
        );
        expect(stepPatch({ 'precognition-success': 'true', 'halogen-form-state': header })).toEqual(patch);
    });

    it('is undefined without the header', () => {
        expect(stepPatch({ 'precognition-success': 'true' })).toBeUndefined();
    });
});
