import { expect, it } from 'vitest';
import {
    holdsNested,
    isObject,
    keepSame,
    keyFaults,
    keyValueOf,
    keyValuePairs,
    sameItems,
    sameJson,
    sameValues,
} from './json';

it('recognizes JSON objects, excluding arrays and null', () => {
    expect(isObject({})).toBe(true);
    expect(isObject([])).toBe(false);
    expect(isObject(null)).toBe(false);
    expect(isObject('text')).toBe(false);
});

it('compares the serialized values and keeps types and list order distinct', () => {
    expect(sameJson({ items: [1, null] }, { items: [1, null] })).toBe(true);
    expect(sameJson({ items: [1, null] }, { items: [null, 1] })).toBe(false);
    expect(sameJson('1', 1)).toBe(false);
    expect(sameJson(undefined, null)).toBe(false);
});

it('compares lists by their items, and records by their values whatever the order of their names', () => {
    const tag = { id: 1 };
    expect(sameItems([tag, NaN], [tag, NaN])).toBe(true);
    expect(sameItems([tag], [{ id: 1 }])).toBe(false);
    expect(sameItems([tag], [tag, tag])).toBe(false);
    expect(sameValues({ title: 'a', tags: [tag] }, { tags: [{ id: 1 }], title: 'a' })).toBe(true);
    expect(sameValues({ title: 'a' }, { title: 'a', slug: null })).toBe(false);
});

it('keeps an object that reads the same, and the values that stay in one that changed', () => {
    const before = { navigation: [{ label: 'Posts' }], locale: 'en' };
    expect(keepSame(undefined, before)).toBe(before);
    expect(keepSame(before, structuredClone(before))).toBe(before);
    const after = keepSame(before, { navigation: [{ label: 'Posts' }], locale: 'vi' });
    expect(after).toEqual({ navigation: [{ label: 'Posts' }], locale: 'vi' });
    expect(after.navigation).toBe(before.navigation);
});

it('takes a list as a value of a record alone', () => {
    // @ts-expect-error A list would come back as an object.
    keepSame([1], [2]);
    expect(keepSame({ items: [1] }, { items: [2] })).toEqual({ items: [2] });
});

it('tells a value that came or went from one that stayed', () => {
    const before: Record<string, unknown> = { path: '/admin', tenant: { name: 'The Forge' } };
    expect(keepSame(before, { path: '/admin' })).toEqual({ path: '/admin' });
    expect(keepSame(before, { path: '/admin', home: undefined })).toEqual({ path: '/admin', home: undefined });
});

it("reads a key-value field's pairs from a list in its order, or from an object", () => {
    expect(keyValuePairs([['wifi', 'forge-guest'], ['door', 2468], ['broken'], 'text'])).toEqual([
        ['wifi', 'forge-guest'],
        ['door', '2468'],
    ]);
    expect(keyValuePairs({ door: '2468', notes: null })).toEqual([
        ['door', '2468'],
        ['notes', ''],
    ]);
    expect(keyValuePairs({ size: { w: 1 } }), 'a nested value as its JSON').toEqual([['size', '{"w":1}']]);
    expect(keyValuePairs(null)).toEqual([]);
});

it('tells pairs that hold a list or an object, which no text edits', () => {
    expect(holdsNested({ weight: 250, notes: null })).toBe(false);
    expect(holdsNested({ size: { w: 1 } })).toBe(true);
    expect(holdsNested([['size', [1, 2]]])).toBe(true);
    expect(holdsNested([['wifi', 'forge-guest']])).toBe(false);
    expect(holdsNested(null)).toBe(false);
});

it('names what keeps a row of pairs from being saved', () => {
    const faults = keyFaults([
        ['wifi', 'old'],
        ['', 'typed'],
        ['', ''],
        ['door', '2468'],
        ['wifi', 'forge-guest'],
    ]);
    expect(faults).toEqual(['repeated', 'missing', null, null, 'repeated']);
});

it('writes the pairs that have a key, each key once, as a list in their order or as an object', () => {
    const pairs: [string, string][] = [
        ['wifi', 'old'],
        [' ', 'typed'],
        ['door', '2468'],
        ['wifi', 'forge-guest'],
    ];
    expect(keyValueOf(pairs, true)).toEqual([
        ['wifi', 'forge-guest'],
        ['door', '2468'],
    ]);
    expect(keyValueOf(pairs, false)).toEqual({ wifi: 'forge-guest', door: '2468' });
});
