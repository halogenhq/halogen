import { describe, expect, it } from 'vitest';
import type { TagsInput } from './contract.gen';
import { suggestedTags, typedTags } from './tags';

const input = (own: Partial<TagsInput> = {}) =>
    ({ component: 'TagsInput', name: 'tags', label: 'Tags', required: false, ...own }) as TagsInput;

describe('suggestedTags', () => {
    it("shows the input's own tags, which the list narrows itself", () => {
        expect(suggestedTags(input({ suggestions: ['rust', 'ops'] }), 'ru', [])).toEqual(['rust', 'ops']);
        expect(suggestedTags(input(), '', [])).toEqual([]);
    });

    it('adds those that the server found to its own that match, each once', () => {
        const searched = input({ searchResults: true, suggestions: ['Rust', 'ops'] });
        expect(suggestedTags(searched, ' ru', ['Rust', 'Ruby'])).toEqual(['Rust', 'Ruby']);
    });
});

describe('typedTags', () => {
    it('spells a suggested tag as the suggestion does, and leaves an accent as typed', () => {
        const typed = (text: string) => typedTags(input(), text, [], ['Rust', 'Hà Nội']).added;
        expect(typed('rust')).toEqual(['Rust']);
        expect(typed('ha noi')).toEqual(['ha noi']);
        expect(typed('  ')).toEqual([]);
    });

    it('splits at the separator, skips the tags held already, and stops at the most', () => {
        const field = input({ separator: ',', maxItems: 3 });
        expect(typedTags(field, 'a, b, a,c,d', ['b'], []).added).toEqual(['a', 'c']);
    });

    it('tells what it takes from what nothing suggests, where it takes no new tags', () => {
        const field = input({ separator: ',', withoutNewTags: true });
        expect(typedTags(field, 'rust, zig', [], ['Rust'])).toEqual({ added: ['Rust'], unknown: ['zig'] });
    });
});
