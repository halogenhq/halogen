/** @module @internal */

// `@halogenhq/core/choices`: the values and the options of a select's control and of a list of checkboxes.
import type { CheckboxListOptions, OptionGroup, SelectOption } from './contract.gen';
import { foldSearch } from './search-fold';

export function toKey(value: unknown) {
    return value === null || value === undefined || value === '' ? null : String(value);
}

// `null` when one of the values has no key.
export function toKeys(values: unknown): string[] | null {
    const keys = Array.isArray(values) ? values.map(toKey) : [];
    return keys.length > 0 && keys.every((key) => key !== null) ? (keys as string[]) : null;
}

export function toList(value: unknown) {
    return Array.isArray(value) ? value.map(String) : [];
}

// Each word of the search is in an option's heading, label or description, folded alike.
export function findOptions(
    { options = [], optionGroups = [] }: CheckboxListOptions,
    search: string,
    descriptions: Record<string, string> = {},
): { options: SelectOption[]; optionGroups: OptionGroup[] } {
    const words = foldSearch(search)
        .split(/\p{White_Space}+/u)
        .filter((word) => word !== '');
    const found = (options: SelectOption[], heading = '') =>
        options.filter((option) => {
            const description = descriptions[option.value] ?? option.description ?? '';
            const text = foldSearch(`${heading}\n${option.label}\n${description}`);
            return words.every((word) => text.includes(word));
        });
    return {
        options: found(options),
        optionGroups: optionGroups
            .map((group) => ({ ...group, options: found(group.options, group.label) }))
            .filter((group) => group.options.length > 0),
    };
}

// Checks each of `keys`, or unchecks them once all are.
export function toggleKeys(checked: string[], keys: string[]): string[] {
    return keys.every((key) => checked.includes(key))
        ? checked.filter((key) => !keys.includes(key))
        : [...checked, ...keys.filter((key) => !checked.includes(key))];
}

// An option with those under it, as a tree's control takes them.
type OptionNode = { value: string; label: string; children?: OptionNode[] };

// Each option goes under the one whose value is its `parent`.
export function nestOptions(options: SelectOption[]): OptionNode[] {
    const children = new Map<string | null, SelectOption[]>();
    for (const option of options) {
        const parent = option.parent ?? null;
        children.set(parent, [...(children.get(parent) ?? []), option]);
    }
    // Only what hangs from the root shows, so an option whose parent is missing leaves with its own children.
    const under = (parent: string | null): OptionNode[] =>
        (children.get(parent) ?? []).map((option) => {
            const nested = under(option.value);
            return nested.length > 0
                ? { value: option.value, label: option.label, children: nested }
                : { value: option.value, label: option.label };
        });
    return under(null);
}

// They start expanded, so that the chosen option shows.
export function optionAncestors(options: SelectOption[], value: string | null): string[] {
    const parents = new Map(options.map((option) => [option.value, option.parent ?? null]));
    const above: string[] = [];
    let parent = value === null ? null : (parents.get(value) ?? null);
    while (parent !== null && !above.includes(parent)) {
        above.push(parent);
        parent = parents.get(parent) ?? null;
    }
    return above;
}

// `titleAttribute` is the related model's column that labels its records, which a created record takes from the search.
// `query` follows each of the modal's URLs, as the type of a polymorphic relation's record select.
export type OptionFormTarget = {
    url: string;
    query: string;
    create: boolean;
    edit: boolean;
    label: string;
    titleAttribute?: string;
};
