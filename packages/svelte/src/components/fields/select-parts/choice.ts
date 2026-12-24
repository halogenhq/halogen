import type { Select, SelectOption } from '@halogenhq/core';
import type { ListData } from '@ui-sdk/svelte/select';

// `label` is empty for options without a heading, which a line sets apart from a group before them.
export type Group = { label: string; items: SelectOption[] };

// The field's own, or else the catalog's.
type Messages = {
    loading: string;
    failed: string;
    empty: string;
};

export type Choice = {
    name: string;
    id: string;
    // In the order shown.
    options: SelectOption[];
    // When some options have a heading.
    groups: Group[] | null;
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
    messages: Messages;
    // When the field sets one.
    side?: 'top' | 'bottom';
};

export type SingleProps = {
    choice: Choice;
    value: string | null;
    onChange: (key: string | null) => void;
    onBlur?: () => void;
};

export type ListProps = {
    choice: Choice;
    value: string[];
    onChange: (keys: string[]) => void;
    onBlur?: () => void;
};

// The key itself when no option has it.
export function labelOf(options: SelectOption[], key: string) {
    return options.find((option) => option.value === key)?.label ?? key;
}

// UI SDK's list knows every label from it before it first opens.
export function listData(choice: Choice, isDisabled: (key: string) => boolean): ListData {
    const item = ({ value, label }: SelectOption) => ({
        value,
        label,
        disabled: isDisabled(value),
        // A user may know a country by its code.
        keywords: choice.codes ? [value] : undefined,
    });
    if (choice.groups === null) return choice.options.map(item);
    return choice.groups.flatMap((group): ListData =>
        group.label === ''
            ? group.items.map(item)
            : [{ type: 'group' as const, label: group.label, items: group.items.map(item) }],
    );
}

// Whether the user can't change the choice, which then shows no clear, chevron or option form.
export function isLocked(choice: Pick<Choice, 'disabled' | 'readOnly'>) {
    return choice.disabled || choice.readOnly;
}

export const hasPrefix = ({ affixes }: Choice) => !!(affixes?.prefix || affixes?.prefixIcon);

export const hasSuffix = ({ affixes }: Choice) => !!(affixes?.suffix || affixes?.suffixIcon);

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
