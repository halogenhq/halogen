import { describe, expect, it } from 'vitest';
import en from '../lang/en.json';
import { registerCatalog } from './catalog';
import {
    findOptions,
    nestOptions,
    optionAncestors,
    toggleKeys,
    toKeys,
    branchValues,
    hasPrefix,
    hasSuffix,
    isLocked,
    listData,
    offeredValue,
    optionOf,
    optionsNotice,
    parentKeys,
    withGoneOptions,
} from './choices';
import { translator } from './i18n';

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

describe('withGoneOptions', () => {
    const base = { name: 'channels', label: 'Channels', required: false };
    const web = { value: 'web', label: 'Website' };

    it('adds each value that no option has, once, labelled by itself', () => {
        const list = {
            ...base,
            component: 'CheckboxList' as const,
            options: [web],
            optionGroups: [{ label: 'Paper', options: [{ value: 'print', label: 'Print' }] }],
        };
        expect(withGoneOptions(list, [['fax', 'print'], ['fax', 3], null]).options).toEqual([
            web,
            { value: 'fax', label: 'fax' },
            { value: '3', label: '3' },
        ]);
        expect(withGoneOptions(list, [['web'], []])).toBe(list);
    });

    it('leaves a yes or no, and options that the server finds', () => {
        const radio = { ...base, component: 'Radio' as const };
        const list = { ...base, component: 'CheckboxList' as const };
        for (const component of [
            { ...radio, boolean: true },
            { ...radio, optionsFrom: 'kind' },
            { ...list, recordOptions: true },
            { ...list, relationship: { titleAttribute: 'name' } },
        ]) {
            expect(withGoneOptions(component, [true, 'fax'])).toBe(component);
        }
    });
});

describe('toKeys', () => {
    it('is null once a value has no key', () => {
        expect(toKeys([1, '2'])).toEqual(['1', '2']);
        expect(toKeys([1, ''])).toBeNull();
        expect(toKeys([])).toBeNull();
    });
});

describe('a select', () => {
    const options = [
        { value: 'vn', label: 'Vietnam' },
        { value: 'fr', label: 'France' },
    ];

    it('gives its list each option, by its heading where some have one, and finds a code by its value', () => {
        const isDisabled = (key: string) => key === 'fr';
        const vietnam = { value: 'vn', label: 'Vietnam', disabled: false, keywords: undefined };
        const france = { value: 'fr', label: 'France', disabled: true, keywords: undefined };
        expect(listData({ options, groups: null, codes: false }, isDisabled)).toEqual([vietnam, france]);
        expect(listData({ options, groups: null, codes: true }, isDisabled)[0]).toEqual({
            ...vietnam,
            keywords: ['vn'],
        });
        const groups = [
            { label: '', items: [options[0]!] },
            { label: 'Europe', items: [options[1]!] },
        ];
        expect(listData({ options, groups, codes: false }, isDisabled)).toEqual([
            vietnam,
            { type: 'group', label: 'Europe', items: [france] },
        ]);
    });

    it('labels a value that no option has by its key', () => {
        expect(optionOf(options, 'vn')).toBe(options[0]);
        expect(optionOf(options, 'de')).toEqual({ value: 'de', label: 'de' });
    });

    it('drops the choices that the options leave out, and answers the same value while it drops none', () => {
        const kept = ['vn', 'fr'];
        expect(offeredValue(kept, options)).toBe(kept);
        expect(offeredValue(['vn', 'de'], options)).toEqual(['vn']);
        expect([offeredValue('vn', options), offeredValue('de', options), offeredValue(null, options)]).toEqual([
            'vn',
            null,
            null,
        ]);
    });

    it("takes one field's value, or the list of several's once each has one", () => {
        expect([parentKeys('country', 3), parentKeys('country', ''), parentKeys(undefined, undefined)]).toEqual([
            '3',
            null,
            null,
        ]);
        expect([parentKeys(['country', 'city'], [3, 'a']), parentKeys(['country', 'city'], [3, null])]).toEqual([
            ['3', 'a'],
            null,
        ]);
    });

    it('says why there are no options to show', () => {
        registerCatalog('/admin/lang/en.js', en);
        const t = translator({ panel: { locale: 'en', catalogUrl: '/admin/lang/en.js' } });
        const found = { options: [], loaded: true, failed: false };
        expect(optionsNotice({ ...found, loaded: false }, t)).toBeNull();
        expect(optionsNotice({ ...found, options }, t)).toBeNull();
        expect(optionsNotice(found, t)).toEqual({ text: 'No options found' });
        expect(optionsNotice({ ...found, loaded: false }, t, 'Country')).toEqual({ text: 'Choose Country first' });
        expect(optionsNotice({ ...found, failed: true }, t)).toMatchObject({ role: 'alert' });
    });

    it('is locked while it is disabled or read-only, and knows its affixes', () => {
        expect(isLocked({ disabled: false, readOnly: false })).toBe(false);
        expect(isLocked({ disabled: false, readOnly: true })).toBe(true);
        expect(isLocked({ disabled: true, readOnly: false })).toBe(true);
        expect([hasPrefix({ affixes: { prefix: '$' } }), hasSuffix({ affixes: { prefix: '$' } })]).toEqual([
            true,
            false,
        ]);
        expect([hasPrefix({}), hasSuffix({ affixes: { suffixIcon: 'check' } })]).toEqual([false, true]);
    });
});

it('opens a tree at each option that has children', () => {
    const tree = nestOptions([
        { value: '1', label: 'Engineering' },
        { value: '2', label: 'Rust', parent: '1' },
        { value: '3', label: 'Async', parent: '2' },
        { value: '4', label: 'Culture' },
    ]);
    expect(branchValues(tree)).toEqual(['1', '2']);
});
