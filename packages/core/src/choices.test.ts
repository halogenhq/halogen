import { describe, expect, it } from 'vitest';
import { nestOptions, optionAncestors, toKeys } from './choices';

describe('a tree of options', () => {
    const categories = [
        { value: '1', label: 'Engineering' },
        { value: '2', label: 'Rust', parent: '1' },
        { value: '3', label: 'Async', parent: '2' },
        { value: '4', label: 'Culture' },
    ];

    it('nests the options under their parents, leaving out those whose parent is missing', () => {
        expect(nestOptions(categories.filter((category) => category.value !== '2'))).toEqual([
            { value: '1', label: 'Engineering' },
            { value: '4', label: 'Culture' },
        ]);
        expect(nestOptions(categories)[0]).toEqual({
            value: '1',
            label: 'Engineering',
            children: [{ value: '2', label: 'Rust', children: [{ value: '3', label: 'Async' }] }],
        });
    });

    it('names the options above the chosen one', () => {
        expect(optionAncestors(categories, '3')).toEqual(['2', '1']);
        expect(optionAncestors(categories, null)).toEqual([]);
    });
});

describe('toKeys', () => {
    it('is null once a value has no key', () => {
        expect(toKeys([1, '2'])).toEqual(['1', '2']);
        expect(toKeys([1, ''])).toBeNull();
        expect(toKeys([])).toBeNull();
    });
});
