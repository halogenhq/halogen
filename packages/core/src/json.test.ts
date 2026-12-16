import { expect, it } from 'vitest';
import { isObject, keepSame, sameItems, sameJson, sameValues } from './json';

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

it('tells a value that came or went from one that stayed', () => {
    const before: Record<string, unknown> = { path: '/admin', tenant: { name: 'The Forge' } };
    expect(keepSame(before, { path: '/admin' })).toEqual({ path: '/admin' });
    expect(keepSame(before, { path: '/admin', home: undefined })).toEqual({ path: '/admin', home: undefined });
});
