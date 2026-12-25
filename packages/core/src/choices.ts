// `@halogenhq/core/choices`: the values and the options of a select's control.
import type { SelectOption } from './contract.gen';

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

// An option with those under it, as a tree's control takes them.
export type OptionNode = { value: string; label: string; children?: OptionNode[] };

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
