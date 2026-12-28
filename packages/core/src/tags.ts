/** @module @internal */

import type { TagsInput } from './contract.gen';
import { trim } from './whitespace';

const inAnyCase = (tag: string) => tag.toLocaleLowerCase();

// The tags that the list shows: the input's own that hold `query`, and those that the server `found` for it.
export function suggestedTags({ suggestions, searchResults }: TagsInput, query: string, found: string[]): string[] {
    if (!searchResults) return suggestions ?? [];
    const own = (suggestions ?? []).filter((tag) => inAnyCase(tag).includes(inAnyCase(trim(query))));
    return [...new Set([...own, ...found])];
}

// What `typed` adds to `tags`, split at the separator: a suggested tag as the suggestion spells it, and any other as the
// user does, or as `unknown` where the input takes no new ones.
export function typedTags(
    { separator, maxItems, suggestions, withoutNewTags }: TagsInput,
    typed: string,
    tags: string[],
    shown: string[],
): { added: string[]; unknown: string[] } {
    const suggested = [...shown, ...(suggestions ?? [])];
    const added: string[] = [];
    const unknown: string[] = [];
    for (const text of (separator ? typed.split(separator) : [typed]).map(trim)) {
        if (text === '') continue;
        const known = suggested.includes(text)
            ? text
            : suggested.find((suggestion) => inAnyCase(suggestion) === inAnyCase(text));
        const tag = known ?? text;
        if (tags.includes(tag) || added.includes(tag)) continue;
        if (known === undefined && withoutNewTags) unknown.push(text);
        else if (maxItems == null || tags.length + added.length < maxItems) added.push(tag);
    }
    return { added, unknown };
}
