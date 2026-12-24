import type { Filter, FilterForm, FilterValue } from '@halogenhq/core';

export type FilterProps<F extends Filter = Filter> = {
    filter: F;
    // `undefined` when the table isn't filtered by it.
    value: FilterValue | undefined;
    // What the list filters by, and what the filter's form holds of it.
    applied?: FilterValue;
    form?: FilterForm;
    // By value, with those of the related records that the filter has chosen.
    labels: Record<string, string>;
    // A relationship filter searches its options under the resource's URL.
    optionsUrl: string;
    // The label above the control names it, unless `popup` does.
    labelId?: string;
    popup?: FilterPopup;
};

export type FilterEmits = { change: [value: FilterValue | undefined] };

// With the control's `trigger` slot in place of the select's own trigger: a button that says what the filter keeps, such
// as "Stage: Draft", and binds the slot's `props`.
export type FilterPopup = {
    label: string;
    defaultOpen?: boolean;
    onOpenChange?: (open: boolean) => void;
    onOpenChangeComplete?: (open: boolean) => void;
};

export type FilterSlots = { trigger?: (scope: { props: Record<string, unknown> }) => unknown };

// The checkbox at the option's start takes the place of the check at its end.
export const CHECKBOX_ITEM = 'ps-2 pe-2 [&>.absolute]:hidden!';
