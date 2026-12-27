import { describe, expect, it } from 'vitest';
import type { FieldComponent } from './components';
import type { FieldBase } from './contract.gen';
import { itemPatches, mergePatches, movedPaths, resolveForm, stepPatch, withStateValue } from './form-patches';

const base: FieldBase = { name: 'field', label: 'Field', required: false };

function field(component: FieldComponent['component'], props: Partial<FieldComponent> = {}): FieldComponent {
    return { ...base, ...props, component } as FieldComponent;
}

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

    it('sets a password, which never starts from a record', () => {
        const token = field('TextInput', { name: 'api_token', type: 'password' });
        expect(withStateValue([token], { api_token: '' }, 'api_token', 'k7Qx')).toEqual({ api_token: 'k7Qx' });
        expect(withStateValue([token], { api_token: 'k7Qx' }, 'api_token', null)).toEqual({ api_token: '' });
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

describe('mergePatches', () => {
    it("keeps each field's keys that a later answer leaves out", () => {
        expect(
            mergePatches(
                { notes: { hidden: true, required: true } },
                { notes: { hidden: false }, room: { disabled: true } },
            ),
        ).toEqual({ notes: { hidden: false, required: true }, room: { disabled: true } });
    });
});
