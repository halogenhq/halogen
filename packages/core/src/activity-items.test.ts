import { describe, expect, it } from 'vitest';
import { changeOptionLabel, changeParts, type ChangeParts, heldItems } from './activity-items';
import type { ActivityChange, Component, Repeater } from './contract.gen';
import type { Locale, Translator } from './i18n';
import { itemLabel } from './list-fields';

const t = ((key: string, values: Record<string, unknown> = {}) =>
    key.endsWith('numbered')
        ? `${values.position}. ${values.label}`
        : `Item ${values.position}`) as unknown as Translator;
const locale: Locale = { t, language: 'en', formattingLocale: 'en', timeZone: 'Asia/Ho_Chi_Minh', direction: 'ltr' };

const field = (component: string, name: string, props: object = {}) =>
    ({ component, name, label: name, required: false, ...props }) as unknown as Component;
const cues = field('Repeater', 'cues', { columns: {}, children: [field('TextInput', 'name')] });
const slots = (props: object = {}) =>
    field('Repeater', 'slots', {
        columns: {},
        children: [field('TextInput', 'title'), field('TextInput', 'minutes'), cues],
        ...props,
    });
const change = (component: Component, old: unknown, current: unknown, more: object = {}): ActivityChange => ({
    field: (component as { name: string }).name,
    label: 'Slots',
    old,
    new: current,
    component,
    ...more,
});
const keyed = { itemKeys: { slots: 'id', 'slots.cues': 'id' } };

// `kind name: field old>new`, with the changes of a nested list in brackets.
function told(change: ActivityChange): string[] | undefined {
    const parts = changeParts(change, locale);
    if (!parts) return;
    return textOf(parts);
}

function textOf(parts: ChangeParts): string[] {
    if (parts.kind === 'choices')
        return [...parts.added.map((name) => `added ${name}`), ...parts.removed.map((name) => `removed ${name}`)];
    const items = parts.items.map(({ kind, name, changes }) => {
        const values = changes.map((one) => {
            const nested = changeParts(one, locale);
            const value = nested ? `[${textOf(nested).join('; ')}]` : `${String(one.old)}>${String(one.new)}`;
            return `${one.label} ${value}`;
        });
        return [`${kind} ${name}`, ...values].join(': ');
    });
    return parts.reordered ? [...items, 'reordered'] : items;
}

describe('the items of related records', () => {
    it('tells the changed fields of a changed item alone, by its place', () => {
        const old = [{ id: 1 }, { id: 2, title: 'Talk', minutes: 5 }];
        expect(told(change(slots(), old, [{ id: 1 }, { id: 2, title: 'Talk', minutes: 8 }], keyed))).toEqual([
            'changed Item 2: minutes 5>8',
        ]);
    });

    it('reads an entry that holds every item whole as one that holds the unchanged ones by key', () => {
        const [one, two] = [
            { id: 1, title: 'Doors', minutes: 30, cues: [{ id: 7, name: 'Lights' }] },
            { id: 2, title: 'Talk', minutes: 5, cues: [] },
        ];
        const whole = change(slots(), [one, two], [one, { ...two, minutes: 8 }], keyed);
        const trimmed = change(slots(), [{ id: 1 }, two], [{ id: 1 }, { ...two, minutes: 8 }], keyed);
        expect(told(whole)).toEqual(['changed Item 2: minutes 5>8']);
        expect(told(trimmed)).toEqual(told(whole));
    });

    it('tells an added and a removed item with its values, by its label', () => {
        const old = [{ id: 1 }, { id: 2, title: 'Drinks', minutes: 45 }];
        const current = [{ id: 1 }, { id: '9', title: 'Lightning talks', minutes: 15, cues: [] }];
        expect(told(change(slots({ itemLabel: 'title' }), old, current, keyed))).toEqual([
            'added Lightning talks: minutes null>15',
            'removed Drinks: minutes 45>null',
        ]);
        expect(told(change(slots(), old, null, keyed))).toEqual([
            'removed Item 1',
            'removed Item 2: title Drinks>null: minutes 45>null',
        ]);
    });

    it('pairs items whose key two of them share by what they hold, then in their order', () => {
        const fee = (id: unknown, title?: string) => ({ id, ...(title === undefined ? {} : { title }) });
        const read = (old: object[], current: object[]) => told(change(slots(), old, current, keyed));
        expect(read([fee(1, 'A'), fee('1', 'B')], [fee(1, 'C'), fee('1', 'B')])).toEqual(['changed Item 1: title A>C']);
        expect(read([fee(1, 'A'), fee(1, 'B')], [fee(1, 'A'), fee(1, 'C')])).toEqual(['changed Item 2: title B>C']);
        expect(read([fee(1, 'A'), fee(1, 'B')], [fee(1, 'B')])).toEqual(['removed Item 1: title A>null']);
        expect(read([{ title: 'A' }, { title: 'B' }], [{ title: 'A' }, { title: 'C' }])).toEqual([
            'changed Item 2: title B>C',
        ]);
        expect(read([fee(5, 'A')], [fee('5', 'B')])).toEqual(['changed Item 1: title A>B']);
    });

    it('tells a field that the create and the edit page each declare once, as the edit page does', () => {
        const minutes = (label: string, hiddenOn: string[]) => field('TextInput', 'minutes', { label, hiddenOn });
        const children = [minutes('Planned', ['edit']), field('TextInput', 'title'), minutes('Played', ['create'])];
        const old = [{ id: 1, minutes: 30 }];
        expect(told(change(slots({ children }), old, [{ id: 1, minutes: 45 }], keyed))).toEqual([
            'changed Item 1: Played 30>45',
        ]);
    });

    it('tells a new order once, and not when an added or a removed item alone moved the others', () => {
        const items = (...ids: number[]) => ids.map((id) => ({ id }));
        const order = (old: object[], current: object[]) => {
            const parts = changeParts(change(slots(), old, current, keyed), locale);
            return parts?.kind === 'items' && parts.reordered;
        };
        expect(order(items(1, 2, 3), items(1, 3, 2))).toBe(true);
        expect(order(items(1, 2, 3), items(2, 3))).toBe(false);
        expect(order(items(1, 2), items(9, 1, 2))).toBe(false);
    });

    it('follows the same rules in a nested list', () => {
        const old = [{ id: 1, title: 'Talk', cues: [{ id: 3 }, { id: 4, name: 'Lights' }] }];
        const current = [
            {
                id: 1,
                title: 'Talk',
                cues: [{ id: 3 }, { id: 4, name: 'Lights down' }, { id: 5, name: 'Curtain' }],
            },
        ];
        expect(told(change(slots(), old, current, keyed))).toEqual([
            'changed Item 1: cues [changed Item 2: name Lights>Lights down; added Item 3: name null>Curtain]',
        ]);
    });

    it('names a row of a join table by the title of its record, or its key without one', () => {
        const bands = field('Repeater', 'bands', {
            columns: {},
            children: [field('Select', 'id'), field('TextInput', 'fee')],
        });
        const labels = { 'bands.id': [{ value: '4', label: 'Ada' }] };
        const old = [
            { id: '4', fee: 5 },
            { id: '6', fee: 5 },
        ];
        const current = [{ id: '4', fee: 9 }];
        const more = { itemKeys: { bands: 'id' }, optionLabels: labels };
        expect(told(change(bands, old, current, more))).toEqual(['changed Ada: fee 5>9', 'removed 6: fee 5>null']);
    });
});

describe('the items of a JSON list', () => {
    it('pairs equal items first, then those of one label, then the rest in order', () => {
        const [ada, grace, alan] = [
            { title: 'Ada', minutes: 5 },
            { title: 'Grace', minutes: 5 },
            { title: 'Alan', minutes: 5 },
        ];
        expect(told(change(slots(), [ada, grace, alan], [grace, alan]))).toEqual([
            'removed Item 1: title Ada>null: minutes 5>null',
        ]);
        const list = slots({ itemLabel: 'title' });
        expect(told(change(list, [ada, grace, alan], [{ ...grace, minutes: 8 }, alan]))).toEqual([
            'changed Grace: minutes 5>8',
            'removed Ada: minutes 5>null',
        ]);
        expect(told(change(list, [ada], [{ title: 'Ada Lovelace', minutes: 5 }]))).toEqual([
            'changed Ada Lovelace: title Ada>Ada Lovelace',
        ]);
        expect(told(change(list, [ada, grace], [grace, ada]))).toEqual(['reordered']);
    });

    it('finds no change in the order of the names, or between an absent value and none', () => {
        const old = [{ title: 'Ada', minutes: 5 }];
        expect(told(change(slots(), old, [{ minutes: 5, title: 'Ada', cues: null }]))).toEqual([]);
    });

    it('pairs a block with one of its type, and names it by its place', () => {
        const sections = field('Builder', 'sections', {
            blocks: [
                { name: 'heading', label: 'Heading', columns: {}, children: [field('TextInput', 'content')] },
                { name: 'story', label: 'Story', columns: {}, children: [field('Select', 'post_id')] },
            ],
        });
        const old = [
            { type: 'heading', data: { content: 'News' } },
            { type: 'story', data: { post_id: '3' } },
        ];
        const current = [
            { type: 'story', data: { post_id: '5' } },
            { type: 'heading', data: { content: 'News' } },
        ];
        expect(told(change(sections, old, current))).toEqual(['changed 1. Story: post_id 3>5', 'reordered']);
    });
});

describe('choices', () => {
    const tags = field('Select', 'tags', { multiple: true, options: [{ value: '8', label: 'Go' }] });

    it('tells what was added and removed, by title, by option or by key', () => {
        const optionLabels = { tags: [{ value: '5', label: 'Rust' }] };
        expect(told(change(tags, ['3', '4'], ['4', '5', '8'], { optionLabels }))).toEqual([
            'added Rust',
            'added Go',
            'removed 3',
        ]);
        expect(told(change(tags, null, ['8']))).toEqual(['added Go']);
    });

    it('tells what a relation manager linked, and a list that an action reported', () => {
        const linked = { field: 'relationManager:tags', label: 'Tags', old: ['3', '5'], new: [] };
        const optionLabels = { 'relationManager:tags': [{ value: '5', label: 'Rust' }] };
        expect(told({ ...linked, optionLabels })).toEqual(['removed 3', 'removed Rust']);
        expect(told({ field: 'feeds', label: 'Feeds', old: ['rss'], new: ['rss', 'atom'] })).toEqual(['added atom']);
        expect(told({ field: 'feeds', label: 'Feeds', old: [], new: [{ url: '/rss' }] })).toBeUndefined();
    });

    it('leaves a new order, a single value and a field of another kind to their values', () => {
        expect(told(change(tags, ['3', '4'], ['4', '3']))).toBeUndefined();
        expect(told(change(field('Select', 'reviewer'), '2', '5'))).toBeUndefined();
        expect(told(change(field('KeyValue', 'links'), [['a', 'b']], [['a', 'c']]))).toBeUndefined();
        expect(told({ field: 'tags', label: 'Tags', old: null, new: null, masked: true })).toBeUndefined();
    });
});

it('names the records of each side of a change', () => {
    const optionLabels = {
        reviewer: [
            { value: '2', label: 'Minh' },
            { value: '5', label: 'Chi' },
        ],
    };
    const reviewer = change(field('Select', 'reviewer'), 2, '5', { optionLabels });
    expect([changeOptionLabel(reviewer, 2), changeOptionLabel(reviewer, '5'), changeOptionLabel(reviewer, 9)]).toEqual([
        'Minh',
        'Chi',
        undefined,
    ]);
    expect(changeOptionLabel(reviewer, ['5', '9'])).toEqual([
        { value: '5', label: 'Chi' },
        { value: '9', label: '9' },
    ]);
});

it('keeps the title of the type that an item held, where two records share a key', () => {
    const items = field('Repeater', 'items', {
        columns: {},
        children: [field('Select', 'type'), field('Select', 'subject', { optionsFrom: 'type' })],
    });
    const optionLabels = {
        'items.subject': [
            { value: '3', label: 'A post', parent: 'post' },
            { value: '3', label: 'A video', parent: 'video' },
            { value: '4', label: 'Another video', parent: 'video' },
        ],
    };
    const parts = changeParts(
        change(items, [{ type: 'video', subject: '4' }], [{ type: 'video', subject: '3' }], { optionLabels }),
        locale,
    );
    const subject = parts?.kind === 'items' ? parts.items[0].changes[0] : undefined;
    expect(subject && changeOptionLabel(subject, '3')).toBe('A video');
});

it('names an item by an amount of money as the form reads it', () => {
    const fees = field('Repeater', 'fees', {
        itemLabel: 'fee',
        children: [field('TextInput', 'fee', { currency: 'USD', minorUnits: true })],
    });
    expect(told(change(fees, [], [{ fee: 1999 }]))).toEqual(['added $19.99']);
    expect(itemLabel({ fee: 1999 }, fees as Repeater, locale)).toBe('$19.99');
    expect(itemLabel({ fee: '19.x' }, fees as Repeater, locale)).toBe('19.x');
});

it("names an item by a date as the form reads it, in the panel's time zone", () => {
    const slots = field('Repeater', 'slots', { itemLabel: 'start', children: [field('DateTimePicker', 'start')] });
    expect(told(change(slots, [], [{ start: '2026-03-04T18:30:00Z' }]))).toEqual([
        expect.stringMatching(/^added Mar 5, 2026, 1:30\sAM$/),
    ]);
    expect(itemLabel({ start: '2026-03-04T18:30:00Z' }, slots as Repeater, locale)).toMatch(/^Mar 5, 2026, 1:30\sAM$/);
});

it('lists the items that one side holds, with their values', () => {
    const speakers = change(slots({ itemLabel: 'title' }), [{ title: 'Ada', minutes: 5 }], []);
    expect(
        heldItems(speakers, speakers.old, locale)?.map(({ name, changes }) => [name, changes.map((one) => one.new)]),
    ).toEqual([['Ada', [5]]]);
    expect(heldItems(change(field('TextInput', 'title'), 'a', 'b'), 'a', locale)).toBeUndefined();
});
