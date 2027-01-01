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
        const saved = { id: 1, name: 'Tess', bio: 'Writes about Rust', $version: '"v2"' };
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
        const saved = { id: 1, name: 'Tess', bio: 'Writes', $version: '"v2"' };
        const values = initialValues(fields, saved);
        expect(keepEdits({ fields, base, mine, latest, saved, values, only: ['password'], moves: [] })).toEqual({
            name: 'Tessa',
            bio: 'Writes',
            password: 'correct horse battery',
        });
    });

    it('keeps a field that the user set back while the save ran', () => {
        const mine = { name: 'Tessa', bio: 'Writes', password: '' };
        const latest = { ...base };
        const saved = { id: 1, name: 'Tessa', bio: 'Writes', $version: '"v2"' };
        const values = initialValues(fields, saved);
        expect(keepEdits({ fields, base, mine, latest, saved, values, only: ['name'], moves: [] })).toEqual(base);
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

    describe('of a repeater of related records', () => {
        const lines = (props: Partial<FieldComponent> = {}) => [
            field('Repeater', {
                name: 'lines',
                children: [field('TextInput', { name: 'title' }), field('TextInput', { name: 'note' })],
                ...props,
            } as Partial<FieldComponent>),
        ];
        const kept = (
            fields: FormField[],
            [mine, latest, saved]: [mine: unknown[], latest: unknown[], saved: unknown[]],
        ) =>
            keepLater({
                fields,
                mine: { lines: mine } as never,
                latest: { lines: latest } as never,
                saved: { lines: saved } as never,
                moves: [],
            }).lines;
        const row = (title: string, note = '') => ({ title, note });

        it('gives the new items their keys by what they hold when the keys keep no order', () => {
            const sent = [row('B'), row('A')];
            const latest = [row('B', 'Later'), row('A')];
            const saved = [
                { id: '0a', ...row('A') },
                { id: '0b', ...row('B') },
            ];
            expect(kept(lines({ withoutReordering: true }), [sent, latest, saved])).toEqual([
                { id: '0b', ...row('B', 'Later') },
                { id: '0a', ...row('A') },
            ]);
        });

        it('gives no key to new items that hold the same when the keys keep no order', () => {
            const sent = [row('A'), row('A')];
            const latest = [row('A', 'Later'), row('A')];
            const saved = [
                { id: '0a', ...row('A') },
                { id: '0b', ...row('A') },
            ];
            expect(kept(lines({ withoutReordering: true }), [sent, latest, saved])).toEqual(latest);
        });

        it('gives the new items their keys in their order when the list or the keys keep it', () => {
            const sent = [row('A'), row('A')];
            const latest = [row('A', 'Later'), row('A')];
            const uuids = [
                { id: '0b', ...row('A') },
                { id: '0a', ...row('A') },
            ];
            expect(kept(lines(), [sent, latest, uuids])).toEqual([{ id: '0b', ...latest[0] }, uuids[1]]);
            const numbers = [
                { id: 8, ...row('A') },
                { id: 9, ...row('A') },
            ];
            expect(kept(lines({ withoutReordering: true }), [sent, latest, numbers])).toEqual([
                { id: 8, ...latest[0] },
                numbers[1],
            ]);
        });

        it("gives a clone its own record's key", () => {
            const one = { id: 1, ...row('A') };
            const copy = { id: 2, ...row('A') };
            expect(
                kept(lines(), [
                    [one, one],
                    [one, { ...one, title: 'B' }],
                    [one, copy],
                ]),
            ).toEqual([one, { ...copy, title: 'B' }]);
        });
    });

    describe('of the passwords in items', () => {
        const children = [
            field('TextInput', { name: 'name' }),
            field('TextInput', { name: 'password', type: 'password' } as Partial<FieldComponent>),
        ];
        const kept = (list: FormField, sent: unknown, latest: unknown, saved: unknown) =>
            keepLater({
                fields: [list],
                mine: { list: sent } as never,
                latest: { list: latest } as never,
                saved: { list: saved } as never,
                moves: [],
            }).list;
        const repeater = field('Repeater', { name: 'list', children } as Partial<FieldComponent>);

        it("starts a record's over from blank, unless the user typed another", () => {
            const saved = [{ id: 1, name: 'Ann', password: '' }];
            const sent = [{ id: 1, name: 'Ann', password: 'secret' }];
            expect(kept(repeater, sent, [{ ...sent[0], name: 'Anna' }], saved)).toEqual([
                { ...saved[0], name: 'Anna' },
            ]);
            expect(kept(repeater, sent, [{ ...sent[0], password: 'other' }], saved)).toEqual([
                { ...saved[0], password: 'other' },
            ]);
        });

        it('takes the new key of an item in a JSON column that the save changed', () => {
            const row = (name: string, key: string, password = '') => ({ name, password, _key: key });
            const sent = [row('Anna', 'a', 'secret'), row('Bo', 'b')];
            const latest = [row('Anna Lee', 'a', 'secret'), row('Bo', 'b')];
            const saved = [row('Anna', 'a2'), row('Bo', 'b')];
            expect(kept(repeater, sent, latest, saved)).toEqual([row('Anna Lee', 'a2'), row('Bo', 'b')]);

            const builder = field('Builder', {
                name: 'list',
                blocks: [{ name: 'login', label: 'Login', children }],
            } as Partial<FieldComponent>);
            const blocks = (rows: object[]) => rows.map((data) => ({ type: 'login', data }));
            expect(kept(builder, blocks(sent), blocks(latest), blocks(saved))).toEqual(
                blocks([row('Anna Lee', 'a2'), row('Bo', 'b')]),
            );
        });
    });

    it("replaces an upload's token in a rich text that the user goes on typing, in either format", () => {
        const fields = [field('RichEditor', { name: 'body' })];
        const html = (id: string, text: string) =>
            `<p>${text} <span data-type="mention" data-id="7">@Ann</span></p><img src="/${id}?a=1" alt="a > b" data-id="${id}">`;
        const doc = (id: string, text: string) => ({
            type: 'doc',
            content: [
                { type: 'paragraph', content: [{ type: 'text', text }] },
                { type: 'image', attrs: { id, src: null, alt: 'a' } },
            ],
        });
        for (const body of [html, doc]) {
            const values = keepLater({
                fields,
                mine: { body: body('token', 'See') } as never,
                latest: { body: body('token', 'See this') } as never,
                saved: { body: body('posts/a.png', 'See') } as never,
                moves: [],
            });
            expect(values.body).toEqual(body('posts/a.png', 'See this'));
        }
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
