import { expect, it } from 'vitest';
import { isObject, sameJson } from './json';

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
