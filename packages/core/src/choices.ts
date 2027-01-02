/** @module @internal */

// `@halogenhq/core/choices`: the values and the options of a select's control and of a list of checkboxes.
import type { FormDataConvertible } from '@inertiajs/core';
import type { ListData } from '@ui-sdk/core';
import type {
    CheckboxList,
    CheckboxListOptions,
    OptionGroup,
    OptionsFrom,
    Radio,
    Select,
    SelectOption,
    ToggleButtons,
} from './contract.gen';
import type { Translator } from './i18n';
import { foldSearch } from './search-fold';

export function toKey(value: unknown) {
    return value === null || value === undefined || value === '' ? null : String(value);
}

// `null` when one of the values has no key.
export function toKeys(values: unknown): string[] | null {
    const keys = Array.isArray(values) ? values.map(toKey) : [];
    return keys.length > 0 && keys.every((key) => key !== null) ? (keys as string[]) : null;
}

// The values of the fields that options depend on, as the field-options endpoint takes them: one field's, or the list of
// several's, and `null` while one of them has none.
export function parentKeys(from: OptionsFrom | undefined, value: unknown): string | string[] | null {
    return Array.isArray(from) ? toKeys(value) : toKey(value);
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

// The values of those with children, which a tree shows open.
export function branchValues(nodes: OptionNode[]): string[] {
    return nodes.flatMap((node) => (node.children ? [node.value, ...branchValues(node.children)] : []));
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

// `label` is empty for options without a heading, which a line sets apart from a group before them.
type ChoiceGroup = { label: string; items: SelectOption[] };

export type SelectChoice = {
    name: string;
    id: string;
    // In the order shown.
    options: SelectOption[];
    // When some options have a heading.
    groups: ChoiceGroup[] | null;
    // Whose values are codes, such as a country's, which a search finds too.
    codes: boolean;
    // A chosen value's, which may be one that the options leave out.
    label: (key: string) => string;
    // They show but can't be chosen.
    disabledOptions: string[];
    // What a multiple select holds at most.
    maxItems: number | null;
    // The user orders the choices.
    reorderable: boolean;
    required: boolean;
    clearable: boolean;
    disabled: boolean;
    readOnly: boolean;
    placeholder: string;
    // Disabled until the field that it depends on has a value, which its placeholder asks for.
    waiting?: boolean;
    invalid: boolean;
    describedBy?: string;
    // The label that its control draws, in a row of filters.
    labelInside?: string;
    affixes?: Pick<Select, 'prefix' | 'prefixIcon' | 'suffix' | 'suffixIcon'>;
    // The field's own, or else the catalog's.
    messages: { loading: string; failed: string; empty: string };
    // When the field sets one.
    side?: 'top' | 'bottom';
};

// UI SDK's list knows every label from it before it first opens.
export function listData(
    { options, groups, codes }: Pick<SelectChoice, 'options' | 'groups' | 'codes'>,
    isDisabled: (key: string) => boolean,
): ListData {
    const item = ({ value, label }: SelectOption) => ({
        value,
        label,
        disabled: isDisabled(value),
        // A user may know a country by its code.
        keywords: codes ? [value] : undefined,
    });
    if (groups === null) return options.map(item);
    return groups.flatMap((group): ListData =>
        group.label === ''
            ? group.items.map(item)
            : [{ type: 'group' as const, label: group.label, items: group.items.map(item) }],
    );
}

// Whether the user can't change the choice, which then shows no clear, chevron or option form.
export function isLocked(choice: Pick<SelectChoice, 'disabled' | 'readOnly'>): boolean {
    return choice.disabled || choice.readOnly;
}

export const hasPrefix = ({ affixes }: Pick<SelectChoice, 'affixes'>) => !!(affixes?.prefix || affixes?.prefixIcon);

export const hasSuffix = ({ affixes }: Pick<SelectChoice, 'affixes'>) => !!(affixes?.suffix || affixes?.suffixIcon);

// Labelled by its key when none of them has it.
export function optionOf(options: SelectOption[], key: string): SelectOption {
    return options.find((option) => option.value === key) ?? { value: key, label: key };
}

// The value itself when every choice is among the options, or else without the others.
export function offeredValue(value: FormDataConvertible, options: SelectOption[]): FormDataConvertible {
    const isOffered = (key: string) => options.some((option) => option.value === key);
    if (Array.isArray(value)) {
        const kept = value.filter((key) => isOffered(String(key)));
        return kept.length === value.length ? value : kept;
    }
    const key = toKey(value);
    return key === null || isOffered(key) ? value : null;
}

// A record keeps a value whose option is gone, so the field shows each value that it has `held` and no fixed option has,
// labelled by itself. Options that the server finds have a rule of their own.
export function withGoneOptions<C extends CheckboxList | Radio | ToggleButtons>(component: C, held: unknown[]): C {
    const { options = [], optionsFrom } = component;
    const isFixed =
        !('boolean' in component && component.boolean) && !('relationship' in component && component.relationship);
    if (optionsFrom || !isFixed || ('recordOptions' in component && component.recordOptions)) return component;
    const groups = 'optionGroups' in component ? (component.optionGroups ?? []) : [];
    const known = new Set([...options, ...groups.flatMap((group) => group.options)].map((option) => option.value));
    const gone = new Set(held.flat().map(toKey));
    const missing = [...gone].filter((key) => key !== null && !known.has(key)) as string[];
    if (missing.length === 0) return component;
    return { ...component, options: [...options, ...missing.map((key) => ({ value: key, label: key }))] };
}

// What stands where a field shows its options at once and the server gave none.
export type OptionsNotice = { text: string; role?: 'alert' };

// `waitsFor` labels the field that needs a value before there are options.
export function optionsNotice(
    { options, loaded, failed }: { options: SelectOption[]; loaded: boolean; failed: boolean },
    t: Translator,
    waitsFor?: string,
): OptionsNotice | null {
    if (failed) return { text: t('forms.fields.select.failed'), role: 'alert' };
    if (waitsFor !== undefined) return { text: t('forms.fields.select.waiting', { label: waitsFor }) };
    return loaded && options.length === 0 ? { text: t('forms.fields.select.empty') } : null;
}
