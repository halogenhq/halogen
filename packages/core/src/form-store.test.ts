import { describe, expect, it, vi } from 'vitest';
import {
    chosenOptionLabel,
    derivedValues,
    followers,
    initialValue,
    initialValues,
    isLocked,
    keepEdits,
    keepLater,
    mergeConflict,
    numberValue,
    pageCards,
    resolveForm,
    runTransform,
    shownFields,
    siblingChoices,
    textValue,
} from './form-store';
import type { AnyComponent, FieldComponent } from './components';
import type { FieldBase } from './schema.gen';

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
        ];
        expect(shownFields(components, 'create').map(({ name }) => name)).toEqual([
            'title',
            'password',
            'published',
            'views',
        ]);
        expect(shownFields(components, 'edit').map(({ name }) => name)).toEqual(['title', 'published', 'views']);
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

describe('pageCards', () => {
    const title = field('TextInput', { name: 'title' });
    const slug = field('TextInput', { name: 'slug', hiddenOn: ['view'] } as Partial<FieldComponent>);
    const section = (heading: string, children: AnyComponent[] = []) =>
        ({ component: 'Section', heading, children }) as AnyComponent;

    it('puts each run of loose components in a card of its own between the components that draw theirs (U7)', () => {
        const publishing = section('Publishing');
        const body = field('Textarea', { name: 'body' });
        expect(pageCards([title, slug, publishing, body], 'edit')).toEqual([
            { framed: false, components: [title, slug] },
            { framed: true, components: [publishing] },
            { framed: false, components: [body] },
        ]);
        expect(pageCards([title, slug], 'view'), 'a component that the page hides joins no card').toEqual([
            { framed: false, components: [title] },
        ]);
    });

    it('frames a main column of sections beside an aside, and tabs in their container', () => {
        const columns = {
            component: 'Flex',
            children: [{ component: 'Group', children: [section('Content'), section('Media')] }, section('Status')],
        } as AnyComponent;
        const tabs = { component: 'Tabs', children: [] } as AnyComponent;
        expect(pageCards([columns, tabs], 'edit').map(({ framed }) => framed)).toEqual([true, true]);
        const loose = { component: 'Flex', children: [section('Content'), title] } as AnyComponent;
        const bare = { component: 'Tabs', contained: false, children: [] } as AnyComponent;
        expect(pageCards([loose, bare], 'edit')).toEqual([{ framed: false, components: [loose, bare] }]);
    });
});
