import { describe, expect, it } from 'vitest';
import type { FieldComponent, FormField } from './components';
import type { FieldBase } from './contract.gen';
import { keepEdits, keepLater, mergeConflict, mergeSaved } from './form-merge';
import { initialValues } from './form-values';

const base: FieldBase = { name: 'field', label: 'Field', required: false };

function field(component: FieldComponent['component'], props: Partial<FieldComponent> = {}): FieldComponent {
    return { ...base, ...props, component } as FieldComponent;
}

describe("a related record's layout", () => {
    const customer: FormField = {
        component: 'RelatedRecord',
        name: 'customer',
        key: 'id',
        label: 'Customer',
        required: false,
        children: [field('TextInput', { name: 'email' })],
    };
    const fields = [customer];
    const ada = { id: 7, email: 'ada@example.com' };
    const mine = { customer: { ...ada, email: 'ada@lovelace.dev' } };

    it("takes their record once another save relates another, since the user's values were the last one's", () => {
        const grace = { id: 8, email: 'grace@example.com' };
        const merged = { base: { customer: grace }, values: { customer: grace }, conflicts: [] };
        expect(mergeConflict({ fields, base: { customer: ada }, mine, theirs: { customer: grace } })).toEqual(merged);
        const reloaded = { fields, base: { customer: ada }, snapshot: mine, latest: mine, theirs: { customer: grace } };
        expect(mergeSaved(reloaded)).toEqual(merged);
    });

    it('starts blank once the record is gone', () => {
        const { values } = mergeConflict({ fields, base: { customer: ada }, mine, theirs: { customer: null } });
        expect(values).toEqual({ customer: { email: '' } });
    });

    it('asks which values to keep of the record that both changed', () => {
        const theirs = { customer: { ...ada, email: 'ada@babbage.dev' } };
        const { conflicts } = mergeConflict({ fields, base: { customer: ada }, mine, theirs });
        expect(conflicts).toEqual([{ field: customer, mine: mine.customer, theirs: theirs.customer }]);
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
        expect(mergeConflict({ fields, base, mine, theirs })).toEqual({
            base: { title: 'Their title', body: 'Text', published: true, password: '' },
            values: { title: 'Their title', body: 'My text', published: true, password: 'a new one' },
            conflicts: [],
        });
    });

    it("keeps this form's value of a field that both changed, and lists the conflict", () => {
        const mine = { ...base, title: 'My title' };
        const theirs = { title: 'Their title', body: null, published: false };
        const merge = mergeConflict({ fields, base, mine, theirs });
        expect(merge.values).toEqual({ ...base, title: 'My title', body: null });
        expect(merge.conflicts).toEqual([{ field: fields[0], mine: 'My title', theirs: 'Their title' }]);
    });

    it('sees no conflict where both made the same change', () => {
        const mine = { ...base, published: true };
        expect(mergeConflict({ fields, base, mine, theirs: { ...base, published: true } }).conflicts).toEqual([]);
    });

    it('adopts the records that another save linked, when this form left them alone', () => {
        const tags = [field('TextInput', { name: 'title' }), field('Select', { name: 'tags', multiple: true })];
        const opened = { title: 'Hello', tags: ['1'] };
        const merge = mergeConflict({
            fields: tags,
            base: opened,
            mine: { ...opened, title: 'Mine' },
            theirs: { title: 'Hello', tags: ['2', '3'] },
        });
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
        expect(keepEdits({ fields, base, mine, latest: mine, saved, values, only: ['password'], moves: [] })).toEqual({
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
        expect(keepEdits({ fields, base, mine, latest, saved, values, only: ['password'], moves: [] })).toEqual({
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
        expect(keepLater({ fields, mine, latest, saved, moves: [] })).toEqual({
            title: 'Lifetimes, explained',
            content: 'Borrowing rules',
        });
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
        expect(mergeSaved({ fields, base, snapshot: mine, latest: mine, theirs })).toEqual({
            base: { ...base, excerpt: 'Their excerpt' },
            values: { ...mine, excerpt: 'Their excerpt' },
            conflicts: [],
        });
    });

    it('keeps the text typed while the reload ran, against the snapshot taken when it began', () => {
        const typed = { ...base, excerpt: 'Short, and more' };
        const merge = mergeSaved({
            fields,
            base,
            snapshot: base,
            latest: typed,
            theirs: { title: 'Hello', excerpt: 'Their excerpt' },
        });
        expect(merge.values.excerpt).toBe('Short, and more');
        expect(merge.base.excerpt).toBe('Short');
        expect(merge.conflicts).toEqual([{ field: fields[1], mine: 'Short, and more', theirs: 'Their excerpt' }]);
    });

    it('keeps the old base of a conflict, so that a save over the old version still conflicts', () => {
        const mine = { ...base, title: 'My title' };
        const merge = mergeSaved({
            fields,
            base,
            snapshot: mine,
            latest: mine,
            theirs: { title: 'Their title', excerpt: 'Short' },
        });
        expect(merge.base).toEqual(base);
        expect(merge.values).toEqual(mine);
        expect(merge.conflicts).toEqual([{ field: fields[0], mine: 'My title', theirs: 'Their title' }]);
        expect(
            mergeConflict({ fields, base: merge.base, mine: merge.values, theirs: { title: 'Their title' } }).conflicts,
        ).toHaveLength(1);
    });

    it('sees no conflict where the user made the saved change, and leaves a password alone', () => {
        const mine = { ...base, title: 'Same', password: 'secret' };
        const merge = mergeSaved({
            fields,
            base,
            snapshot: mine,
            latest: mine,
            theirs: { title: 'Same', excerpt: 'Short' },
        });
        expect(merge).toEqual({ base: { ...base, title: 'Same' }, values: mine, conflicts: [] });
    });
});
