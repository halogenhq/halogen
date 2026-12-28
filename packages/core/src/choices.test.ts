import { describe, expect, it } from 'vitest';
import { findOptions, nestOptions, optionAncestors, toggleKeys, toKeys } from './choices';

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

describe('findOptions', () => {
    const cities = {
        options: [{ value: 'hn', label: 'Hà Nội' }],
        optionGroups: [
            {
                label: 'Posts',
                options: [
                    { value: 'create', label: 'Create', description: 'PostPolicy::create' },
                    { value: 'delete', label: 'Delete', description: 'PostPolicy::delete' },
                ],
            },
            { label: 'Comments', options: [{ value: 'reply', label: 'Create' }] },
        ],
    };
    const found = (search: string, descriptions?: Record<string, string>) => {
        const { options, optionGroups } = findOptions(cities, search, descriptions);
        return [...options, ...optionGroups.flatMap((group) => group.options)].map((option) => option.value);
    };

    it('reads the label, the description and the heading, folded', () => {
        expect(found(' ')).toEqual(['hn', 'create', 'delete', 'reply']);
        expect(found('ha noi')).toEqual(['hn']);
        expect(found('policy::d')).toEqual(['delete']);
        expect(found('COMMENTS')).toEqual(['reply']);
        expect(found('capital', { hn: 'The capital' })).toEqual(['hn']);
        expect(findOptions(cities, 'reply').optionGroups).toEqual([]);
    });

    it('finds an option by words from several of them', () => {
        expect(found('create posts')).toEqual(['create']);
        expect(found('create venues')).toEqual([]);
    });
});

describe('toggleKeys', () => {
    it('checks the rest, then unchecks them all, and leaves the others', () => {
        expect(toggleKeys(['hidden', 'a'], ['a', 'b'])).toEqual(['hidden', 'a', 'b']);
        expect(toggleKeys(['hidden', 'a', 'b'], ['a', 'b'])).toEqual(['hidden']);
    });
});

describe('toKeys', () => {
    it('is null once a value has no key', () => {
        expect(toKeys([1, '2'])).toEqual(['1', '2']);
        expect(toKeys([1, ''])).toBeNull();
        expect(toKeys([])).toBeNull();
    });
});
